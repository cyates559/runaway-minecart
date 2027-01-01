// Second throwaway sketch (several small drops a cube, at most four connections a point): a track network that is calculated from the seed and the place.
// No random retry anywhere: every function below runs once, and a cube's track needs only the
// cubes it touches. Where a result is bad it is kept and counted (check.js), never redrawn.
// Lengths in metres, z up. Layer k's doors lie near z = GAP * k.
(function (root) {
  const S = 480, GAP = 48, LAYERS = 10;         // a cube's side; height of a layer; layers in a cube
  const CELL = 60, JIT = 11, NEAR = 38, NEARD = 47;         // points: one per cell, moved by up to JIT; least spacing
  const RING = 60, CT = 14, LANE = 2.1, RAIM = 18;       // points round a drop; half the gap of a double track; radius aimed at
  const TSHARE = 0.42, TMAX = 26;               // a bend may use this share of the way to the nearest point
  const CREST = 1 / 60, SAG = 1 / 14, STEEP = 1, CALM = 0.045, ENDS = 0.09; // how fast a track may tip over (24 m/s stays on), and level out; steepest
  const BRIDGE = 2.9, SHORT = 250, DOOR = 13;                           // over and under: each line moves this much

  function hash(...a) {                         // whole numbers in, 0..1 out
    let h = 0x9e3779b9;
    for (const v of a) { h ^= v | 0; h = Math.imul(h ^ (h >>> 16), 0x85ebca6b); h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35); h ^= h >>> 16; }
    return (h >>> 0) / 4294967296;
  }
  const mod2 = n => ((n % 2) + 2) % 2;
  const dist = (a, b) => Math.hypot(a.x - b.x, a.y - b.y);
  const dir = (a, b) => { const l = dist(a, b) || 1; return { x: (b.x - a.x) / l, y: (b.y - a.y) / l }; };
  const turn = (u, v) => Math.acos(Math.max(-1, Math.min(1, u.x * v.x + u.y * v.y)));
  const radius = (T, th) => th < 0.01 ? 9999 : T / Math.tan(Math.min(th, 3.1) / 2);

  // Bowyer-Watson: the triangles of a set of points. Their edges never cross.
  function triangulate(p) {
    const n = p.length, B = 1e5, q = p.concat([{ x: -B, y: -B }, { x: B * 2, y: -B }, { x: -B, y: B * 2 }]);
    const circ = (a, b, c) => {
      const A = q[a], bx = q[b].x - A.x, by = q[b].y - A.y, cx = q[c].x - A.x, cy = q[c].y - A.y;
      const d = 2 * (bx * cy - by * cx), b2 = bx * bx + by * by, c2 = cx * cx + cy * cy;
      const x = (cy * b2 - by * c2) / d, y = (bx * c2 - cx * b2) / d;
      return { a, b, c, x: A.x + x, y: A.y + y, r: x * x + y * y };
    };
    let t = [circ(n, n + 1, n + 2)];
    for (let i = 0; i < n; i++) {
      const edge = new Map(), keep = [];
      for (const s of t) {
        if ((s.x - p[i].x) ** 2 + (s.y - p[i].y) ** 2 < s.r * (1 - 1e-12)) {
          for (const [a, b] of [[s.a, s.b], [s.b, s.c], [s.c, s.a]]) {
            const k = a < b ? a * 1000 + b : b * 1000 + a;
            edge.has(k) ? edge.set(k, null) : edge.set(k, [a, b]);
          }
        } else keep.push(s);
      }
      for (const e of edge.values()) if (e) {
        const [a, b] = e, cr = (q[b].x - q[a].x) * (p[i].y - q[a].y) - (q[b].y - q[a].y) * (p[i].x - q[a].x);
        if (Math.abs(cr) > 1e-6) keep.push(circ(a, b, i));
      }
      t = keep;
    }
    return t.filter(s => s.a < n && s.b < n && s.c < n).map(s => [s.a, s.b, s.c]);
  }

  // A straight of length L whose slopes at its ends are given: the most and the least it can fall while it
  // tips over no faster than CREST and levels out no faster than SAG (f times that, if f is given).
  function limits(L, ma, mb, f = 1) {
    const c = CREST * f, g = SAG * f;
    let hi = (L + ma / c + mb / g) / (1 / c + 1 / g); hi = Math.max(ma, mb, Math.min(STEEP, hi));
    let lo = (ma / g + mb / c - L) / (1 / c + 1 / g); lo = Math.min(ma, mb, Math.max(0.004, lo));
    const make = (m, k1, k2) => { const x1 = Math.abs(m - ma) / k1, x2 = Math.abs(m - mb) / k2, a = L - x2; const at = x => x < x1 ? ma * x + Math.sign(m - ma) * k1 * x * x / 2 : x < a ? at0 + m * (x - x1) : at0 + m * (a - x1) + m * (x - a) - Math.sign(m - mb) * k2 * (x - a) ** 2 / 2; const at0 = ma * x1 + Math.sign(m - ma) * k1 * x1 * x1 / 2; return { at, fall: at(L), ok: x1 + x2 <= L + 1e-6 }; };
    return { most: make(hi, c, g), least: make(lo, g, c) };
  }
  // The fall of a straight, place by place: a mix of the two, so it keeps both limits whenever it can.
  function profile(L, ma, mb, D) {
    let f = 1, l = limits(L, ma, mb); const fits = l => l.most.ok && l.least.ok && D <= l.most.fall + 1e-6 && D >= l.least.fall - 1e-6;
    const ok = fits(l); if (!ok) { let a = 1, b = 400; for (let n = 0; n < 24; n++) { f = Math.sqrt(a * b); fits(limits(L, ma, mb, f)) ? b = f : a = f; } f = b; l = limits(L, ma, mb, f); }
    const t = Math.max(0, Math.min(1, (D - l.least.fall) / (l.most.fall - l.least.fall || 1)));
    return { ok, f, at: x => t * l.most.at(x) + (1 - t) * l.least.at(x) };
  }

  function World(seed) {
    const H = (...a) => hash(seed, ...a), memo = new Map();
    const once = (k, f) => { if (!memo.has(k)) memo.set(k, f()); return memo.get(k); };
    const drains = (i, j, k) => mod2(i + j + k) === 0;   // true: its doors lead in, its middle leads down

    // A door lies lower the nearer it is to a drop on the side it feeds, so both sides fall alike.
    const level = (d, i, j, k, ax) => {
      const a = [i, j], b = ax ? [i, j + 1] : [i + 1, j], g = drains(i, j, k) ? a : b, o = drains(i, j, k) ? b : a;
      const to = Math.min(...drops(g[0], g[1], k).map(q => dist(d, q.ring[0]) + RING)), from = Math.min(...drops(o[0], o[1], k + 1).map(q => Math.min(dist(d, q.ring[2]), dist(d, q.ring[3])) + RING));
      return Math.max(-DOOR, Math.min(DOOR, GAP * to / (to + from) - GAP / 2));
    };
    // The doors of the face between a cube and its neighbour at +x (axis 0) or +y (axis 1).
    const doors = (i, j, k, ax) => once(`d${i},${j},${k},${ax}`, () => {
      const r = H(i, j, k, ax, 1), v = H(i, j, k, ax, 2), w = H(i, j, k, ax, 3);
      const at = r < 0.5 ? [80 + 100 * v, 300 + 100 * w] : [55 + 50 * v, 190 + 100 * w, 375 + 50 * H(i, j, k, ax, 9)];
      return at.map((s, n) => ({
        id: `D${i},${j},${k},${ax},${n}`, kind: 'door', ax, h: H(i, j, k, ax, 4 + n),
        x: (ax ? i * S + s : (i + 1) * S), y: (ax ? (j + 1) * S : j * S + s),
        z: GAP * k
      })).map(d => ({ ...d, z: GAP * k + level(d, i, j, k, ax) }));
    });
    // The drops out of the gathering cube-layer k into the one below it: one in most quarters of the cube.
    // Five points stand round each: 0 is the way in, 2 and 3 the ways out below, straight on and a little aside.
    const drops = (i, j, k) => once(`c${i},${j},${k}`, () => {
      const out = [], skip = H(i, j, k, 19) < 0.6 ? Math.floor(H(i, j, k, 18) * 4) : -1;
      for (let q = 0; q < 4; q++) if (q !== skip) {
        const c = { id: `C${i},${j},${k},${q}`, kind: 'drop', q, x: i * S + (q & 1) * S / 2 + 105 + 30 * H(i, j, k, 20, q) + (q & 1 ? 0 : 0), y: j * S + (q >> 1) * S / 2 + 105 + 30 * H(i, j, k, 21, q), z: GAP * k - GAP / 2, h: H(i, j, k, 22, q) };
        const rot = H(i, j, k, 23, q) * Math.PI * 2;
        const ring = [0, 62, 145, 215, 298].map((deg, m) => { const a = rot + (deg + 12 * (H(i, j, k, 24, q, m) - 0.5)) * Math.PI / 180, l = RING - 4 + 8 * H(i, j, k, 25, q, m); return { kind: 'ring', q, m, x: c.x + Math.cos(a) * l, y: c.y + Math.sin(a) * l, h: H(i, j, k, 26, q, m) }; });
        out.push({ c, ring });
      }
      return out;
    });

    // One layer of one cube: points, triangles, the chosen lines, heights.
    const plan = (i, j, k) => once(`p${i},${j},${k}`, () => {
      const dr = drains(i, j, k), dp = drops(i, j, dr ? k : k + 1), M0 = dp.length, zc = dp[0].c.z;
      const ds = [
        ...doors(i, j, k, 0).map(d => ({ ...d, nx: -1, ny: 0 })), ...doors(i - 1, j, k, 0).map(d => ({ ...d, nx: 1, ny: 0 })),
        ...doors(i, j, k, 1).map(d => ({ ...d, nx: 0, ny: -1 })), ...doors(i, j - 1, k, 1).map(d => ({ ...d, nx: 0, ny: 1 }))];
      const P = [...dp.map(d => ({ ...d.c })), ...dp.flatMap(d => d.ring.map(r => ({ ...r, id: `R${i},${j},${k},${r.q},${r.m}` }))), ...ds], first = M0 * 6, fixed = P.length;
      for (let a = 0; a < S / CELL; a++) for (let b = 0; b < S / CELL; b++) {
        const q = { id: `P${i},${j},${k},${a},${b}`, kind: 'point', x: i * S + CELL * (a + 0.5) + (H(i, j, k, 30, a, b) - 0.5) * 2 * JIT, y: j * S + CELL * (b + 0.5) + (H(i, j, k, 31, a, b) - 0.5) * 2 * JIT, h: H(i, j, k, 32, a, b) };
        if (P.slice(0, fixed).every(o => dist(o, q) >= (o.kind === 'drop' ? RING + 4 + NEAR : o.kind === 'door' ? NEARD : NEAR))) P.push(q);
      }
      const graphN = P.length;
      for (const [a, b] of [[0, 0], [1, 0], [0, 1], [1, 1]]) P.push({ id: `K${i + a},${j + b},${k}`, kind: 'corner', x: (i + a) * S, y: (j + b) * S, z: GAP * k, h: H(i + a, j + b, k, 33) });
      const tris = triangulate(P);
      const nb = P.map(() => new Set());
      for (const t of tris) for (const [a, b] of [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]]) { nb[a].add(b); nb[b].add(a); }
      // One line into a drop, one or two out of it below, on the other side: they never lie over each other.
      const mine = m => dr ? m === 0 : m === 2 || m === 3;
      const ok = (a, b) => a < graphN && b < graphN && !(P[a].kind === 'door' && P[b].kind === 'door')
        && !(a < M0 && !(P[b].kind === 'ring' && P[b].q === P[a].q && mine(P[b].m))) && !(b < M0 && !(P[a].kind === 'ring' && P[a].q === P[b].q && mine(P[a].m)));
      const adj = P.map((_, a) => [...nb[a]].filter(b => ok(a, b)));
      for (let a = 0; a < P.length; a++) {
        let m = TMAX / TSHARE;
        for (let b = 0; b < graphN; b++) if (b !== a) m = Math.min(m, dist(P[a], P[b]));
        P[a].T = a < M0 ? CT : P[a].kind === 'door' ? TSHARE * NEARD : Math.min(TMAX, TSHARE * m);
      }
      // Heights: 0 at the drop, 1 at every door, and each other point the weighted mean of its
      // neighbours (one set of linear equations). So every point has a lower and a higher neighbour.
      const way = (a, b) => { const t = P[a].T + P[b].T; return Math.max(1, dist(P[a], P[b]) - t) + 0.2 * t; }, ohm = (a, b) => way(a, b) * (a < M0 || b < M0 ? 0.3 : 1);
      const inner = [...Array(graphN).keys()].filter(a => a >= M0 && P[a].kind !== 'door'), no = new Map(inner.map((a, q) => [a, q]));
      const M = inner.map(a => {
        const row = new Float64Array(inner.length + 1);
        for (const b of adj[a]) { const g = 1 / ohm(a, b); row[no.get(a)] += g; if (no.has(b)) row[no.get(b)] -= g; else if (b >= M0) row[inner.length] += g; }
        return row;
      });
      const m = inner.length;
      for (let q = 0; q < m; q++) for (let w = q + 1; w < m; w++) { const f = M[w][q] / M[q][q]; if (f) for (let c = q; c <= m; c++) M[w][c] -= f * M[q][c]; }
      const d = P.map((p, n) => n < M0 ? 0 : p.kind === 'door' ? 1 : p.kind === 'corner' ? Infinity : 0);
      for (let q = m - 1; q >= 0; q--) { let v = M[q][m]; for (let c = q + 1; c < m; c++) v -= M[q][c] * d[inner[c]]; d[inner[q]] = v / M[q][q]; }
      // A filling cube starts with a plunge. A draining one is calm, or has a plunge on the way.
      const wild = dr && H(i, j, k, 42) < 0.5, share = wild ? 0.25 + 0.15 * H(i, j, k, 40) : 0, at = 0.45 + 0.25 * H(i, j, k, 41), bow = dr ? 1.5 + 0.6 * H(i, j, k, 43) : 0.85 + 0.35 * H(i, j, k, 43);
      const fall = u => { const t = Math.max(0, Math.min(1, (u - at) / 0.2)); return (1 - share) * u ** bow + share * t * t * (3 - 2 * t); };
      const span = GAP / 2;
      P.forEach((p, n) => { p.d = d[n]; if (p.z === undefined) p.z = zc + (dr ? 1 : -1) * span * fall(d[n]); });
      const calm = 0.05;

      // One line after another, in a fixed order, each worked out once. Its cheapest way is found in one
      // sweep from its drop outward (every step falls, so there are no circles). Dear: a bend under 18 m,
      // a fifth connection at a point, running beside another line's bend. Cheap: crossing another line.
      const order = [...Array(graphN).keys()].filter(a => d[a] < Infinity).sort((a, b) => d[a] - d[b]);
      const inward = (a, b) => d[b] < d[a] && span * (fall(d[a]) - fall(d[b])) > (P[a].kind === 'door' ? 0 : 0.015 * way(a, b));
      const ang = (o, p) => Math.atan2(P[p].y - P[o].y, P[p].x - P[o].x), within = (x, lo, hi) => { const m = t => ((t - lo) % 6.2831853 + 6.2831853) % 6.2831853; return m(x) < m(hi); };
      const met = P.map(() => []), at4 = P.map(() => new Set());
      const pass = (o, a, n) => {
        const r0 = radius(P[o].T, turn(dir(P[a], P[o]), dir(P[o], P[n]))); let c = r0 < RAIM ? 300 + 60 * (RAIM - r0) : 0;
        const has = at4[o]; if (!has.size) return c;
        const size = has.size + (has.has(a) ? 0 : 1) + (has.has(n) ? 0 : 1);
        if (size > 4) c += 5000;
        if (!has.has(a) && !has.has(n)) c += met[o].some(([b, q]) => within(ang(o, a), ang(o, b), ang(o, q)) !== within(ang(o, n), ang(o, b), ang(o, q))) ? -160 : 400;
        else if (!has.has(a) || !has.has(n)) c += 60;
        return c;
      };
      const sweep = (m, ln) => {
        const v = new Map();
        for (const b of order) for (const a of adj[b]) {
          if (!inward(a, b)) continue;
          const own = dist(P[a], P[b]) * (0.7 + 0.6 * H(i, j, k, 50, ln, a, b));
          if (b < M0) { if (b === m) v.set(a * 1000 + b, { c: own, n: -1 }); continue; }
          if (P[b].kind === 'door') continue;
          let best = null;
          for (const n of adj[b]) { const w = v.get(b * 1000 + n); if (!w) continue; const c = w.c + pass(b, a, n); if (!best || c < best.c) best = { c, n }; }
          if (best) v.set(a * 1000 + b, { c: best.c + own, n: best.n });
        }
        return v;
      };
      // A short line would have to fall too steeply: dear.
      const brief = (v, s, n) => { let a = s, l = 0; while (n >= 0) { l += dist(P[a], P[n]); const w = v.get(a * 1000 + n); a = n; n = w.n; } return Math.max(0, SHORT - l) * 8; };
      const start = (v, s) => { let best = null; for (const n of adj[s]) { const w = v.get(s * 1000 + n); if (!w) continue; const r0 = radius(P[s].T, 2 * turn({ x: P[s].nx, y: P[s].ny }, dir(P[s], P[n]))), c = w.c + (r0 < RAIM ? 300 + 60 * (RAIM - r0) : 0); const o = c + brief(v, s, n); if (!best || o < best.c) best = { c: o, n, s, v }; } return best; };
      const paths = [], lost = [], claimed = new Set(), bare = [];
      const lay = b => {
        const path = [b.s]; let a = b.s, n = b.n;
        while (n >= 0) { path.push(n); const w = b.v.get(a * 1000 + n); a = n; n = w.n; }
        for (let q = 0; q < path.length; q++) { if (q) at4[path[q]].add(path[q - 1]); if (q + 1 < path.length) at4[path[q]].add(path[q + 1]); if (q && q + 1 < path.length) met[path[q]].push([path[q - 1], path[q + 1]]); }
        claimed.add(b.s); paths.push(dr ? path : path.reverse());
      };
      const doorN = ds.map((_, n) => first + n);
      for (let m = 0; m < M0; m++) {             // first a line for every drop
        const v = sweep(m, m), c = doorN.filter(s => !claimed.has(s)).map(s => start(v, s)).filter(Boolean).map(b => ({ ...b, w: b.c + 350 * H(i, j, k, 51, m, b.s) })).sort((a, b) => a.w - b.w)[0];
        c ? lay(c) : bare.push(m);
      }
      for (const s of doorN) if (!claimed.has(s)) { // then one for every door that is left
        let c = null; for (let m = 0; m < M0; m++) { const b = start(sweep(m, s), s); if (b) { b.w = b.c + 250 * H(i, j, k, 52, m, s); if (!c || b.w < c.w) c = b; } }
        c ? lay(c) : lost.push(s);
      }
      return { i, j, k, dr, P, graphN, tris, adj, near: nb.map(v => [...v].filter(b => b < graphN)), paths, lost, bare, calm, M0 };
    });

    // Lines, lanes and what happens at each point. An edge always runs downhill.
    const lines = (i, j, k) => once(`l${i},${j},${k}`, () => {
      const pl = plan(i, j, k), { P, paths } = pl, E = new Map();
      paths.forEach((p, n) => { for (let q = 0; q + 1 < p.length; q++) { const key = p[q] + '>' + p[q + 1]; if (!E.has(key)) E.set(key, { key, a: p[q], b: p[q + 1], use: [] }); E.get(key).use.push({ n, q }); } });
      const side = (o, u, p) => u.x * (p.y - o.y) - u.y * (p.x - o.x);
      for (const e of E.values()) {
        e.A = P[e.a]; e.B = P[e.b]; e.u = dir(e.A, e.B); e.len = dist(e.A, e.B); e.off0 = e.off1 = 0; e.lanes = [0];
        const ends = [e.A.kind, e.B.kind];
        if (e.use.length > 1 && !ends.includes('door') && !ends.includes('drop') && hash(seed, i, j, k, 60, e.a, e.b) < 0.6) {
          const was = e.use.map(w => w.q > 0 ? paths[w.n][w.q - 1] : e.a), next = e.use.map(w => w.q + 2 < paths[w.n].length ? paths[w.n][w.q + 2] : e.b);
          const keyed = e.use.map((w, x) => ({ w, s: new Set(was).size > 1 ? side(e.A, e.u, P[was[x]]) : side(e.B, e.u, P[next[x]]) })).sort((a, b) => a.s - b.s);
          if (keyed[0].s < keyed[keyed.length - 1].s) {
            e.lanes = [-1, 1]; let cut = Math.ceil(keyed.length / 2);
            keyed.forEach((q, x) => { q.w.lane = x < cut ? -1 : 1; });
          }
        }
        for (const w of e.use) w.lane = w.lane || 0;
      }
      // Passes through the inner points, by strand (an edge and a lane).
      const nodes = new Map();
      paths.forEach((p, n) => {
        for (let q = 1; q + 1 < p.length; q++) {
          const a = E.get(p[q - 1] + '>' + p[q]), b = E.get(p[q] + '>' + p[q + 1]);
          const la = a.use.find(w => w.n === n).lane, lb = b.use.find(w => w.n === n).lane, key = a.key + '/' + la + '/' + b.key + '/' + lb;
          if (!nodes.has(p[q])) nodes.set(p[q], { at: p[q], passes: new Map() });
          nodes.get(p[q]).passes.set(key, { a, la, b, lb });
        }
      });
      for (const [a, nd] of nodes) {             // no point takes more room than its bends need
        const ps = [...nd.passes.values()], P0 = P[a], wide = ps.length === 1 ? 28 : 36; P0.T = Math.min(P0.T, Math.max(ps.length === 1 ? 4 : 12, ...ps.map(p => wide * Math.tan(turn(p.a.u, p.b.u) / 2))));
      }
      // The heights, now for the chosen lines alone. Every stretch gets a share of the fall: by its length,
      // and a plunge gets more. Above and below a point the longest way counts, so each stretch must fall.
      const down = (a, b) => (pl.dr ? P[b].d - P[a].d : P[a].d - P[b].d), order = [...new Set([...E.values()].flatMap(e => [e.a, e.b]))].sort(down), into = new Map(), outof = new Map();
      for (const e of E.values()) { into.has(e.b) ? into.get(e.b).push(e) : into.set(e.b, [e]); outof.has(e.a) ? outof.get(e.a).push(e) : outof.set(e.a, [e]); }
      const longest = () => { const up = new Map(), dn = new Map(); for (const p of order) up.set(p, Math.max(0, ...(into.get(p) || []).map(e => up.get(e.a) + e.w))); for (const p of order.slice().reverse()) dn.set(p, Math.max(0, ...(outof.get(p) || []).map(e => dn.get(e.b) + e.w))); return { up, dn }; };
      for (const e of E.values()) { e.L = e.len - e.A.T - e.B.T; e.w = e.len; }
      const set = new Set(order), zs = new Map(), ze = new Map();
      for (const p of order) zs.set(p, into.has(p) ? Math.min(...into.get(p).map(e => zs.get(e.a))) : P[p].z);
      for (const p of order.slice().reverse()) ze.set(p, outof.has(p) ? Math.max(...outof.get(p).map(e => ze.get(e.b))) : P[p].z);
      const top = new Map(), low = new Map(); for (const p of order) top.set(p, into.has(p) ? Math.max(...into.get(p).map(e => top.get(e.a))) : P[p].z); for (const p of order.slice().reverse()) low.set(p, outof.has(p) ? Math.min(...outof.get(p).map(e => low.get(e.b))) : P[p].z);
      const tall = (a, b) => top.get(a) - low.get(b);
      let way = longest();
      for (const e of E.values()) {
        const need = e.need = Math.max(4, tall(e.a, e.b)) / (way.up.get(e.a) + e.len + way.dn.get(e.b)); // the slope if nothing plunged
        e.dive = e.lanes.length === 1 && e.L > 24 && hash(seed, i, j, k, 61, e.a, e.b) < (need > 0.07 ? 0.9 : need > 0.055 ? 0.6 : 0.35);
      }
      for (const p of order) P[p].m = Math.max(0.02, Math.min(0.2, 0.75 * (zs.get(p) - ze.get(p)) / (way.up.get(p) + way.dn.get(p))));
      for (const e of E.values()) { const m = Math.max(0.02, Math.min(0.2, 0.75 * e.need)); e.w = e.dive ? m * (e.A.T + e.B.T) + 0.9 * limits(e.L, m, m).most.fall : m * e.len + Math.min(0.25 * m * e.len, 0.8 * (limits(e.L, m, m).most.fall - m * e.L)); }
      way = longest();
      for (const p of order) { const u = way.up.get(p), q = way.dn.get(p), P0 = P[p]; if (P0.kind !== 'door' && P0.kind !== 'drop') { P0.z = (zs.get(p) * q + ze.get(p) * u) / (u + q); } }
      // All lines at a point lie in one tilted plane, so they meet level wherever they meet.
      for (const [a, nd] of nodes) { let gx = 0, gy = 0; for (const p of nd.passes.values()) { gx -= p.a.u.x + p.b.u.x; gy -= p.a.u.y + p.b.u.y; } const l = Math.hypot(gx, gy) || 1; P[a].gx = gx / l * P[a].m; P[a].gy = gy / l * P[a].m; }
      for (const e of E.values()) for (const p of [e.A, e.B]) {
        if (p.kind === 'door') { const t = pl.dr ? 1 : -1; p.gx = -p.nx * t * ENDS; p.gy = -p.ny * t * ENDS; }
        if (p.kind === 'drop') { const q = drops(i, j, pl.dr ? k : k + 1).find(o => o.c.id === p.id), u = dir(q.ring[0], q.c); p.gx = -u.x * ENDS; p.gy = -u.y * ENDS; }
      }
      // Every stretch has a least and a most it can fall and still be ridden. All of that together is a
      // set of "no further apart than" rules; the shortest ways through them say how far each height may
      // move, and each point in turn takes the nearest allowed height to the one wanted. Where the
      // rules contradict each other, only the stretches in that contradiction are loosened, step by step.
      // A line too short (or too long) for its fall is loosened first, alone.
      for (const e of E.values()) { const ma = -(e.A.gx * e.u.x + e.A.gy * e.u.y), mb = -(e.B.gx * e.u.x + e.B.gy * e.u.y), l = limits(e.L, ma, mb), c = ma * e.A.T + mb * e.B.T, base = c + (ma + mb) / 2 * e.L; e.cap = [base, Math.max(0.01, l.most.fall + c - base)]; e.f = 1; }
      const thin = new Map(), thinUp = new Map(), least = (list, get) => { let b = null; for (const e of list || []) { const o = get(e), v = [o[0] + e.cap[0], o[1] + e.cap[1], o[2]]; if (!b || v[0] + v[1] - v[2] < b[0] + b[1] - b[2]) b = v; } return b; };
      for (const p of order) thinUp.set(p, least(into.get(p), e => thinUp.get(e.a)) || [0, 0, P[p].z]); for (const p of order.slice().reverse()) thin.set(p, least(outof.get(p), e => thin.get(e.b)) || [0, 0, -P[p].z]);
      for (const e of E.values()) { const a = thinUp.get(e.a), b = thin.get(e.b), c = a[0] + e.cap[0] + b[0], v = a[1] + e.cap[1] + b[1]; e.f = Math.max(1, Math.min(40, 1.08 * (a[2] + b[2] - c) / v)); }
      const V = [...set], N0 = V.length, ix = new Map(V.map((p, q) => [p, q])), fixed = V.map((p, q) => q).filter(q => P[V[q]].kind === 'door' || P[V[q]].kind === 'drop');
      const rules = f => {
        const W = new Float64Array(N0 * N0).fill(1e9), nx = new Int16Array(N0 * N0).fill(-1), put = (a, b, v) => { if (v < W[a * N0 + b]) { W[a * N0 + b] = v; nx[a * N0 + b] = b; } };   // z[a] - z[b] <= v
        for (let q = 0; q < N0; q++) W[q * N0 + q] = 0;
        for (const e of E.values()) { const ma = -(e.A.gx * e.u.x + e.A.gy * e.u.y), mb = -(e.B.gx * e.u.x + e.B.gy * e.u.y), l = limits(e.L, ma, mb, f * e.f), c = ma * e.A.T + mb * e.B.T, a = ix.get(e.a), b = ix.get(e.b); put(a, b, l.most.fall * 1 + c); put(b, a, -(Math.max(l.least.fall, 0.01) + c)); }
        for (const a of fixed) for (const b of fixed) put(a, b, P[V[a]].z - P[V[b]].z);
        for (let m = 0; m < pl.M0; m++) for (let q = 0; q < N0; q++) { const p = P[V[q]]; if (p.kind === 'door' || p.kind === 'drop') continue; const far = dist(p, P[m]); if (far > 110) continue; const gap = 3.4, o = ix.get(m); if (o === undefined) continue; pl.dr ? put(o, q, -gap) : put(q, o, -gap); }   // clear of the layer on the other side of a drop
        for (let c = 0; c < N0; c++) for (let a = 0; a < N0; a++) { const v = W[a * N0 + c]; if (v > 1e8) continue; for (let b = 0; b < N0; b++) { const t = v + W[c * N0 + b]; if (t < W[a * N0 + b] - 1e-9) { W[a * N0 + b] = t; nx[a * N0 + b] = nx[a * N0 + c]; } } }
        for (let q = 0; q < N0; q++) if (W[q * N0 + q] < -1e-6) { const on = new Set([q]); let a = q; for (let n = 0; n < 60; n++) { a = nx[a * N0 + q]; if (a < 0 || on.has(a)) break; on.add(a); } return { on }; }
        return { W };
      };
      let loosen = 1, sol = rules(1);
      for (let n = 0; n < 30 && !sol.W; n++) { let any = false; for (const e of E.values()) if (sol.on.has(ix.get(e.a)) && sol.on.has(ix.get(e.b))) { e.f *= 1.35; loosen = Math.max(loosen, e.f); any = true; } if (!any) break; sol = rules(1); }
      const W = sol.W; if (!W) loosen = 99;
      if (W) {
        const put = fixed.slice();
        for (const p of order) { const q = ix.get(p); if (fixed.includes(q)) continue; let lo = -1e9, hi = 1e9; for (const o of put) { const z = P[V[o]].z; hi = Math.min(hi, z + W[q * N0 + o]); lo = Math.max(lo, z - W[o * N0 + q]); } P[p].z = Math.max(lo, Math.min(hi, P[p].z)); put.push(q); }
      }
      // Points without a track: between their neighbours, for the rock.
      for (let n = 0; n < 12; n++) for (let a = 0; a < pl.graphN; a++) if (!set.has(a) && P[a].kind !== 'door' && P[a].kind !== 'drop') { let sw = 0, sz = 0; for (const b of pl.near[a]) { const g = 1 / dist(P[a], P[b]); sw += g; sz += g * P[b].z; } P[a].z = sz / sw; }
      const fallOf = (e, d = 0) => { const ma = -(e.A.gx * e.u.x + e.A.gy * e.u.y), mb = -(e.B.gx * e.u.x + e.B.gy * e.u.y); return { ma, mb, D: e.A.z + e.off0 - e.B.z - e.off1 - ma * e.A.T - mb * e.B.T + d }; };
      const fits = (e, d) => { const { ma, mb, D } = fallOf(e, d); return profile(e.L, ma, mb, D).ok; };
      for (const nd of nodes.values()) {
        const ps = [...nd.passes.values()], ins = new Set(ps.map(p => p.a.key)), outs = new Set(ps.map(p => p.b.key)), N = P[nd.at];
        nd.ins = ins.size; nd.outs = outs.size; nd.type = ins.size > 1 && outs.size > 1 ? 'meet' : ins.size > 1 ? 'merge' : outs.size > 1 ? 'split' : 'through';
        if (nd.type === 'meet') {
          const [p, q] = ps, one = ps.length === 2 && [p.la, p.lb, q.la, q.lb].every(l => l === 0) && ps.every(w => w.a.lanes.length + w.b.lanes.length === 2);
          const ang = o => Math.atan2(o.y - N.y, o.x - N.x), between = (x, lo, hi) => { const m = t => ((t - lo) % 6.2831853 + 6.2831853) % 6.2831853; return m(x) < m(hi); };
          const cross = one && between(ang(q.a.A), ang(p.a.A), ang(p.b.B)) !== between(ang(q.b.B), ang(p.a.A), ang(p.b.B));
          const r = hash(seed, i, j, k, 70, nd.at);
          const can = (up, low) => fits(up.a, -BRIDGE) && fits(up.b, BRIDGE) && fits(low.a, BRIDGE) && fits(low.b, -BRIDGE), s = can(p, q) ? 1 : can(q, p) ? -1 : 0;
          if (cross && r < 0.55 && s) {
            nd.type = 'bridge';
            p.a.off1 = p.b.off0 = s * BRIDGE; q.a.off1 = q.b.off0 = -s * BRIDGE; p.up = s; q.up = -s;
          } else if (cross && r < 0.8) nd.type = 'level crossing';
          else {
            nd.type = 'junction';                // any line in may take any line out that bends well enough
            for (const a of ps.slice()) for (const b of ps.slice()) if (radius(N.T, turn(a.a.u, b.b.u)) >= RAIM) nd.passes.set(a.a.key + '/' + a.la + '/' + b.b.key + '/' + b.lb, { a: a.a, la: a.la, b: b.b, lb: b.lb });
          }
        }
      }
      for (const e of E.values()) { const { ma, mb, D } = fallOf(e); e.prof = profile(e.L, ma, mb, D); e.D = D; }
      return { ...pl, E, nodes, loosen };
    });

    const grad = p => [p.gx || 0, p.gy || 0];
    // The drawn track of one cube-layer: straights, bends, and the passes at its doors and its drop.
    const track = (i, j, k) => once(`t${i},${j},${k}`, () => {
      const L = lines(i, j, k), out = [], tag = `${i},${j},${k}:`;
      const rim = (e, end, lane) => {            // where a strand meets a point's disc
        const p = end ? e.B : e.A, s = end ? -p.T : p.T, [gx, gy] = grad(p), ox = -e.u.y * lane * LANE, oy = e.u.x * lane * LANE;
        const dx = e.u.x * s + ox, dy = e.u.y * s + oy;
        return { x: p.x + dx, y: p.y + dy, z: p.z + (end ? e.off1 : e.off0) + gx * dx + gy * dy, m: gx * e.u.x + gy * e.u.y };
      };
      const strand = (w, e, lane) => w + e.key + '/' + lane;
      for (const e of L.E.values()) for (const lane of e.lanes) {
        const a = rim(e, 0, lane), b = rim(e, 1, lane), l = e.len - e.A.T - e.B.T, n = Math.max(4, Math.ceil(l / 2.5)), pts = [];
        const slope = (b.z - a.z) / l, free = e.lanes.length === 1 && e.A.kind !== 'drop' && e.B.kind !== 'drop' && e.A.kind !== 'door' && e.B.kind !== 'door';
        const jump = free && l > 34 && !e.dive && slope > -0.12 && hash(seed, i, j, k, 80, e.a, e.b) < 0.4;
        for (let q = 0; q <= n; q++) {
          const t = q / n, z = a.z + (b.z - a.z) * t + (e.D * t - e.prof.at(l * t));
          pts.push({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t, z });
        }
        let gap = null;
        if (jump) {
          const g0 = Math.round((l / 2 - 5) / l * n), g1 = Math.round((l / 2 + 5) / l * n); gap = [g0, g1];
          pts.forEach((p, q) => { if (q <= g0) p.z += 0.7 * (q / g0) ** 2; else if (q >= g1) p.z -= 0.6 * ((n - q) / (n - g1)) ** 2; else p.z += 0.7 - 1.3 * (q - g0) / (g1 - g0); });
        }
        out.push({ type: 'line', id: strand(tag, e, lane), pts, gap, e, lane, ends: [e.A.id, e.B.id], plunge: e.D / l > 0.2, tipped: !e.prof.ok, r: 9999 });
      }
      const bend = (p, a, la, b, lb, wa, wb, kind) => {
        const s = rim(a, 1, la), t = rim(b, 0, lb), th = turn(a.u, b.u), r = radius(p.T, th), [gx, gy] = grad(p), off = a.off1;
        const h = th < 0.02 ? p.T * 2 / 3 : 4 / 3 * Math.tan(th / 4) * r, n = Math.max(6, Math.ceil(2 * p.T / 2.5)), pts = [];
        for (let q = 0; q <= n; q++) {
          const v = q / n, w = 1 - v, f = [w * w * w, 3 * w * w * v, 3 * w * v * v, v * v * v];
          const x = f[0] * s.x + f[1] * (s.x + a.u.x * h) + f[2] * (t.x - b.u.x * h) + f[3] * t.x, y = f[0] * s.y + f[1] * (s.y + a.u.y * h) + f[2] * (t.y - b.u.y * h) + f[3] * t.y;
          pts.push({ x, y, z: p.z + off + gx * (x - p.x) + gy * (y - p.y) });
        }
        out.push({ type: 'bend', kind, id: tag + p.id + '|' + strand(wa, a, la) + '|' + strand(wb, b, lb), pts, r, th, from: strand(wa, a, la), to: strand(wb, b, lb), ends: [p.id], over: off });
      };
      for (const nd of L.nodes.values()) for (const p of nd.passes.values()) bend(L.P[nd.at], p.a, p.la, p.b, p.lb, tag, tag, nd.type);
      if (L.dr) {
        // Through each door, out of the neighbour that sent the line.
        for (const e of L.E.values()) if (e.A.kind === 'door') {
          const D = e.A, M = lines(i - D.nx, j - D.ny, k), o = [...M.E.values()].find(q => q.B.id === D.id);
          if (o) bend(D, o, 0, e, 0, `${M.i},${M.j},${M.k}:`, tag, 'door');
        }
        // Down each drop, into the layer below.
        const M = lines(i, j, k - 1);
        for (let m = 0; m < L.M0; m++) for (const e of L.E.values()) if (e.b === m) for (const o of M.E.values()) if (o.a === m) bend(L.P[m], e, 0, o, 0, tag, `${M.i},${M.j},${M.k}:`, 'drop');
      }
      return out;
    });

    return { seed, plan, lines, track, drains, H };
  }
  const api = { World, S, GAP, LAYERS, hash, RAIM };
  if (typeof module !== 'undefined') module.exports = api; else root.NodeSketch = api;
})(typeof self !== "undefined" ? self : globalThis);
