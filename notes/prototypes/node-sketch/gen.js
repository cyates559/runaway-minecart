// Throwaway sketch: a track network that is calculated from the seed and the place.
// No random retry anywhere: every function below runs once, and a cube's track needs only the
// cubes it touches. Where a result is bad it is kept and counted (check.js), never redrawn.
// Lengths in metres, z up. Layer k's doors lie near z = GAP * k.
(function (root) {
  const S = 360, GAP = 45, LAYERS = 8;         // a cube's side; height of a layer; layers in a cube
  const CELL = 60, JIT = 11, NEAR = 38, NEARD = 47;         // points: one per cell, moved by up to JIT; least spacing
  const RING = 70, CT = 20, LANE = 2.1, RAIM = 18;       // points round a drop; half the gap of a double track; radius aimed at
  const TSHARE = 0.42, TMAX = 26;               // a bend may use this share of the way to the nearest point
  const BRIDGE = 2.9;                           // over and under: each line moves this much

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

  function World(seed) {
    const H = (...a) => hash(seed, ...a), memo = new Map();
    const once = (k, f) => { if (!memo.has(k)) memo.set(k, f()); return memo.get(k); };
    const drains = (i, j, k) => mod2(i + j + k) === 0;   // true: its doors lead in, its middle leads down

    // The doors of the face between a cube and its neighbour at +x (axis 0) or +y (axis 1).
    const doors = (i, j, k, ax) => once(`d${i},${j},${k},${ax}`, () => {
      const r = H(i, j, k, ax, 1), v = H(i, j, k, ax, 2), w = H(i, j, k, ax, 3);
      const at = r < 0.25 ? [80 + 200 * v] : r < 0.75 ? [60 + 60 * v, 240 + 60 * w] : [55 + 30 * v, 165 + 30 * w, 275 + 30 * v];
      return at.map((s, n) => ({
        id: `D${i},${j},${k},${ax},${n}`, kind: 'door', ax, h: H(i, j, k, ax, 4 + n),
        x: (ax ? i * S + s : (i + 1) * S), y: (ax ? (j + 1) * S : j * S + s),
        z: GAP * k + 3 * H(i, j, k, ax, 6 + n) - 1.5
      }));
    });
    // The drop out of the draining cube-layer k into the one below it, with the six points round it.
    const drop = (i, j, k) => once(`c${i},${j},${k}`, () => {
      const c = { id: `C${i},${j},${k}`, kind: 'drop', x: i * S + 150 + 60 * H(i, j, k, 20), y: j * S + 150 + 60 * H(i, j, k, 21), z: GAP * k - GAP / 2, h: H(i, j, k, 22) };
      const rot = H(i, j, k, 23) * Math.PI * 2, ring = [];
      for (let m = 0; m < 6; m++) {
        const a = rot + m * Math.PI / 3 + (H(i, j, k, 24, m) - 0.5) * 0.2, r = RING - 4 + 8 * H(i, j, k, 25, m);
        ring.push({ kind: 'ring', m, x: c.x + Math.cos(a) * r, y: c.y + Math.sin(a) * r, h: H(i, j, k, 26, m) });
      }
      return { c, ring };
    });

    // One layer of one cube: points, triangles, the chosen lines, heights.
    const plan = (i, j, k) => once(`p${i},${j},${k}`, () => {
      const dr = drains(i, j, k), { c, ring } = drop(i, j, dr ? k : k + 1);
      const ds = [
        ...doors(i, j, k, 0).map(d => ({ ...d, nx: -1, ny: 0 })), ...doors(i - 1, j, k, 0).map(d => ({ ...d, nx: 1, ny: 0 })),
        ...doors(i, j, k, 1).map(d => ({ ...d, nx: 0, ny: -1 })), ...doors(i, j - 1, k, 1).map(d => ({ ...d, nx: 0, ny: 1 }))];
      const P = [{ ...c }, ...ring.map(r => ({ ...r, id: `R${i},${j},${k},${r.m}` })), ...ds];
      for (let a = 0; a < S / CELL; a++) for (let b = 0; b < S / CELL; b++) {
        const q = { id: `P${i},${j},${k},${a},${b}`, kind: 'point', x: i * S + CELL * (a + 0.5) + (H(i, j, k, 30, a, b) - 0.5) * 2 * JIT, y: j * S + CELL * (b + 0.5) + (H(i, j, k, 31, a, b) - 0.5) * 2 * JIT, h: H(i, j, k, 32, a, b) };
        if (P.slice(0, 7 + ds.length).every(o => dist(o, q) >= (o === P[0] ? RING + 4 + NEAR : o.kind === 'door' ? NEARD : NEAR))) P.push(q);
      }
      const graphN = P.length;
      for (const [a, b] of [[0, 0], [1, 0], [0, 1], [1, 1]]) P.push({ id: `K${i + a},${j + b},${k}`, kind: 'corner', x: (i + a) * S, y: (j + b) * S, z: GAP * k, h: H(i + a, j + b, k, 33) });
      const tris = triangulate(P);
      const nb = P.map(() => new Set());
      for (const t of tris) for (const [a, b] of [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]]) { nb[a].add(b); nb[b].add(a); }
      // Lines in use the even spokes of a drop, lines out the odd ones: they never lie over each other.
      const mine = m => m % 2 === (dr ? 0 : 1);
      const ok = (a, b) => a < graphN && b < graphN && !(P[a].kind === 'door' && P[b].kind === 'door')
        && !(a === 0 && !(P[b].kind === 'ring' && mine(P[b].m))) && !(b === 0 && !(P[a].kind === 'ring' && mine(P[a].m)));
      const adj = P.map((_, a) => [...nb[a]].filter(b => ok(a, b)));
      for (let a = 0; a < P.length; a++) {
        let m = TMAX / TSHARE;
        for (let b = 0; b < graphN; b++) if (b !== a) m = Math.min(m, dist(P[a], P[b]));
        P[a].T = a === 0 ? CT : P[a].kind === 'door' ? TSHARE * NEARD : Math.min(TMAX, TSHARE * m);
      }
      // Heights: 0 at the drop, 1 at every door, and each other point the weighted mean of its
      // neighbours (one set of linear equations). So every point has a lower and a higher neighbour.
      const way = (a, b) => { const t = P[a].T + P[b].T; return Math.max(1, dist(P[a], P[b]) - t) + 0.2 * t; };
      const inner = [...Array(graphN).keys()].filter(a => a !== 0 && P[a].kind !== 'door'), no = new Map(inner.map((a, q) => [a, q]));
      const M = inner.map(a => {
        const row = new Float64Array(inner.length + 1);
        for (const b of adj[a]) { const g = 1 / way(a, b); row[no.get(a)] += g; if (no.has(b)) row[no.get(b)] -= g; else if (b !== 0) row[inner.length] += g; }
        return row;
      });
      const m = inner.length;
      for (let q = 0; q < m; q++) for (let w = q + 1; w < m; w++) { const f = M[w][q] / M[q][q]; if (f) for (let c = q; c <= m; c++) M[w][c] -= f * M[q][c]; }
      const d = P.map((p, n) => n === 0 ? 0 : p.kind === 'door' ? 1 : p.kind === 'corner' ? Infinity : 0);
      for (let q = m - 1; q >= 0; q--) { let v = M[q][m]; for (let c = q + 1; c < m; c++) v -= M[q][c] * d[inner[c]]; d[inner[q]] = v / M[q][q]; }
      // A filling cube starts with a plunge. A draining one is calm, or has a plunge on the way.
      const wild = dr && H(i, j, k, 42) < 0.5, share = wild ? 0.25 + 0.15 * H(i, j, k, 40) : 0, at = 0.45 + 0.25 * H(i, j, k, 41), bow = dr ? 1.5 + 0.6 * H(i, j, k, 43) : 0.85 + 0.35 * H(i, j, k, 43);
      const fall = u => { const t = Math.max(0, Math.min(1, (u - at) / 0.2)); return (1 - share) * u ** bow + share * t * t * (3 - 2 * t); };
      const span = GAP / 2 - 1.5;                // the door heights vary by 1.5
      P.forEach((p, n) => { p.d = d[n]; if (p.z === undefined) p.z = c.z + (dr ? 1 : -1) * span * fall(d[n]); });
      const calm = 0.05;

      // For every spoke: the widest least radius to be had from edge a>b inward. One sweep, near to far.
      const order = [...Array(graphN).keys()].filter(a => d[a] < Infinity).sort((a, b) => d[a] - d[b]);
      const inward = (a, b) => d[b] < d[a] && Math.abs(P[a].z - P[b].z) > 0.015 * way(a, b);
      const spokes = P.slice(0, graphN).map((p, n) => n).filter(n => P[n].kind === 'ring' && mine(P[n].m));
      const best = spokes.map(sp => {
        const v = new Map();
        for (const b of order) for (const a of adj[b]) {
          if (b === 0) { if (a === sp) v.set(a + '>' + b, 9999); continue; }
          if (P[b].kind === 'door' || !inward(a, b)) continue;
          let m = 0;
          for (const n of adj[b]) if (inward(b, n) && v.has(b + '>' + n)) m = Math.max(m, Math.min(v.get(b + '>' + n), radius(P[b].T, turn(dir(P[a], P[b]), dir(P[b], P[n])))));
          if (m > 0) v.set(a + '>' + b, m);
        }
        return v;
      });
      // From every door to the spoke that suits its side, choosing by the seed among the ways that bend well.
      const paths = [], lost = [], used = new Set(), met = new Map();
      // Would a line in from a and out to n cross one that already runs through this point?
      const ang = (o, p) => Math.atan2(P[p].y - P[o].y, P[p].x - P[o].x), within = (x, lo, hi) => { const m = t => ((t - lo) % 6.2831853 + 6.2831853) % 6.2831853; return m(x) < m(hi); };
      const crosses = (o, a, n) => (met.get(o) || []).some(([b, c]) => b !== a && c !== n && within(ang(o, a), ang(o, b), ang(o, c)) !== within(ang(o, n), ang(o, b), ang(o, c)));
      for (let s = 7; s < 7 + ds.length; s++) {
        const D = P[s], rank = best.map((v, m) => {
          let w = 0; for (const n of adj[s]) if (v.has(s + '>' + n)) w = Math.max(w, Math.min(v.get(s + '>' + n), radius(D.T, 2 * turn({ x: D.nx, y: D.ny }, dir(D, P[n])))));
          return { m, w, a: turn(dir(P[0], D), dir(P[0], P[spokes[m]])) };
        }).filter(r => r.w > 0);
        if (!rank.length) { lost.push(s); continue; }
        rank.sort((a, b) => (Math.min(b.w, RAIM) - Math.min(a.w, RAIM)) || (a.a + 3.5 * H(i, j, k, 51, s, a.m) - b.a - 3.5 * H(i, j, k, 51, s, b.m)));
        const v = best[rank[0].m], path = [s]; let at = s, u = { x: D.nx, y: D.ny };
        while (at !== 0) {
          const cand = adj[at].filter(n => (at === 0 || inward(at, n)) && v.has(at + '>' + n)).map(n => {
            const th = turn(u, dir(P[at], P[n])) * (at === s ? 2 : 1);
            return { n, th, r: Math.min(v.get(at + '>' + n), radius(P[at].T, th)) };
          });
          const top = Math.min(RAIM, Math.max(...cand.map(q => q.r)));
          const pick = cand.filter(q => q.r >= top - 1e-9).map(q => ({ ...q, s: q.th * 0.6 + H(i, j, k, 50, s, at, q.n) + (used.has(at + '>' + q.n) ? 0.6 : 0) - (at !== s && crosses(at, path[path.length - 2], q.n) ? 1.2 : 0) - (q.n !== 0 && met.has(q.n) && !used.has(at + '>' + q.n) ? 0.35 : 0) })).sort((a, b) => a.s - b.s)[0];
          used.add(at + '>' + pick.n); u = dir(P[at], P[pick.n]); at = pick.n; path.push(at);
        }
        for (let q = 1; q + 1 < path.length; q++) { if (!met.has(path[q])) met.set(path[q], []); met.get(path[q]).push([path[q - 1], path[q + 1]]); }
        paths.push(dr ? path : path.reverse());
      }
      return { i, j, k, dr, P, graphN, tris, adj, paths, lost, calm };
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
      const falls = (e, d) => e.A.z + e.off0 - e.B.z - e.off1 - d > 0.015 * e.len;
      for (const nd of nodes.values()) {
        const ps = [...nd.passes.values()], ins = new Set(ps.map(p => p.a.key)), outs = new Set(ps.map(p => p.b.key)), N = P[nd.at];
        nd.ins = ins.size; nd.outs = outs.size; nd.type = ins.size > 1 && outs.size > 1 ? 'meet' : ins.size > 1 ? 'merge' : outs.size > 1 ? 'split' : 'through';
        if (nd.type === 'meet') {
          const [p, q] = ps, one = ps.length === 2 && [p.la, p.lb, q.la, q.lb].every(l => l === 0) && ps.every(w => w.a.lanes.length + w.b.lanes.length === 2);
          const ang = o => Math.atan2(o.y - N.y, o.x - N.x), between = (x, lo, hi) => { const m = t => ((t - lo) % 6.2831853 + 6.2831853) % 6.2831853; return m(x) < m(hi); };
          const cross = one && between(ang(q.a.A), ang(p.a.A), ang(p.b.B)) !== between(ang(q.b.B), ang(p.a.A), ang(p.b.B));
          const r = hash(seed, i, j, k, 70, nd.at);
          const can = (up, low) => falls(up.a, BRIDGE) && falls(low.b, BRIDGE), s = can(p, q) ? 1 : can(q, p) ? -1 : 0;
          if (cross && r < 0.55 && s) {
            nd.type = 'bridge';
            p.a.off1 = p.b.off0 = s * BRIDGE; q.a.off1 = q.b.off0 = -s * BRIDGE; p.up = s; q.up = -s;
          } else if (cross && r < 0.8) nd.type = 'level crossing';
          else {
            nd.type = 'junction';                // any line in may take any line out that bends well enough
            for (const a of ps.slice()) for (const b of ps.slice()) if (radius(N.T, turn(a.a.u, b.b.u)) >= RAIM) nd.passes.set(a.a.key + '/' + a.la + '/' + b.b.key + '/' + b.lb, { a: a.a, la: a.la, b: b.b, lb: b.lb });
          }
        }
        // All lines at a point lie in one tilted plane, so they meet level wherever they meet.
        let gx = 0, gy = 0; for (const p of ps) { gx -= p.a.u.x + p.b.u.x; gy -= p.a.u.y + p.b.u.y; }
        const l = Math.hypot(gx, gy) || 1; N.gx = gx / l * pl.calm * 0.3; N.gy = gy / l * pl.calm * 0.3;
      }
      return { ...pl, E, nodes };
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
        const jump = free && l > 34 && slope > -0.2 && hash(seed, i, j, k, 80, e.a, e.b) < 0.4;
        for (let q = 0; q <= n; q++) {
          const t = q / n, t2 = t * t, t3 = t2 * t;
          const z = (2 * t3 - 3 * t2 + 1) * a.z + (t3 - 2 * t2 + t) * l * a.m + (3 * t2 - 2 * t3) * b.z + (t3 - t2) * l * b.m;
          pts.push({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t, z });
        }
        let gap = null;
        if (jump) {
          const g0 = Math.round((l / 2 - 5) / l * n), g1 = Math.round((l / 2 + 5) / l * n); gap = [g0, g1];
          pts.forEach((p, q) => { if (q <= g0) p.z += 0.7 * (q / g0) ** 2; else if (q >= g1) p.z -= 0.6 * ((n - q) / (n - g1)) ** 2; else p.z += 0.7 - 1.3 * (q - g0) / (g1 - g0); });
        }
        out.push({ type: 'line', id: strand(tag, e, lane), pts, gap, e, lane, ends: [e.A.id, e.B.id], plunge: -slope > 0.25, r: 9999 });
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
        // Down the drop, into the layer below.
        const M = lines(i, j, k - 1), ins = [...L.E.values()].filter(e => e.b === 0), outs = [...M.E.values()].filter(e => e.a === 0);
        for (const e of ins) {
          const w = outs.map(o => ({ o, r: radius(L.P[0].T, turn(e.u, o.u)) })).sort((a, b) => b.r - a.r);
          w.forEach((q, n) => { if (n === 0 || q.r >= RAIM) bend(L.P[0], e, 0, q.o, 0, tag, `${M.i},${M.j},${M.k}:`, 'drop'); });
        }
      }
      return out;
    });

    // The height of a layer's own surface above a place (the triangles, filled in).
    const inTri = (A, B, C, x, y) => {
      const det = (B.y - C.y) * (A.x - C.x) + (C.x - B.x) * (A.y - C.y), a = ((B.y - C.y) * (x - C.x) + (C.x - B.x) * (y - C.y)) / det, b = ((C.y - A.y) * (x - C.x) + (A.x - C.x) * (y - C.y)) / det;
      return [a, b, 1 - a - b];
    };
    const surface = (pl, x, y, f) => {
      let bestT = null, bw = -9, bb;
      for (const t of pl.tris) { const w = inTri(pl.P[t[0]], pl.P[t[1]], pl.P[t[2]], x, y), m = Math.min(...w); if (m > bw) { bw = m; bestT = t; bb = w; } if (m >= 0) break; }
      return { t: bestT, v: f(bestT[0]) * bb[0] + f(bestT[1]) * bb[1] + f(bestT[2]) * bb[2] };
    };
    // Rock floor: each point gets a depth under the track, so a support is never taller than that.
    const floor = (i, j, k) => once(`f${i},${j},${k}`, () => {
      const pl = plan(i, j, k), under = pl.P.map(p => {
        let dep = 1 + 10 * p.h * p.h;
        if (p.kind === 'door' || p.kind === 'corner') return p.z - dep;
        if (p.kind === 'drop') { const ring = pl.P.filter(q => q.kind === 'ring'); return ring.reduce((s, q) => s + q.z, 0) / 6 - 2; }
        const lo = plan(i, j, k - 1), below = surface(lo, p.x, p.y, n => lo.P[n].z).v;
        return p.z - Math.max(1, Math.min(dep, p.z - below - 7.5));
      });
      return { pl, under, tris: pl.tris.filter(t => !(pl.dr && t.includes(0))) };
    });
    const floorAt = (i, j, k, x, y) => { const f = floor(i, j, k), s = surface(f.pl, x, y, n => f.under[n]); return f.pl.dr && s.t.includes(0) ? null : s.v; };
    return { seed, plan, lines, track, floor, floorAt, drains };
  }
  const api = { World, S, GAP, LAYERS, hash, RAIM };
  if (typeof module !== 'undefined') module.exports = api; else root.NodeSketch = api;
})(this);
