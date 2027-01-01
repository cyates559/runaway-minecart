// The rock round the tracks, calculated from them. Everything starts as open cave, the whole height of
// the cube. Then: for every stretch of track the triangle on one side of it becomes rock (a wall right
// beside the track, down to about 16 m below it). Where rock of the layer below lies under it, the wall
// goes all the way down and stands on that. A piece with nothing under it is joined to
// the nearest column by a rib of rock along the shortest row of triangles; columns run through all layers, one every 240 m. Last, room for a
// cart is cut out along every track. No retries.
(function (root) {
  const { S, GAP } = root.NodeSketch || require('./gen.js');
  const C = 4, N = S / C, NZ = GAP / C, LOW = 6, R = 22, CAP = 18, DOWN = 17;   // grid step; columns; reach of a wall downward
  function Rock(w) {
    const memo = new Map(), once = (k, f) => { if (!memo.has(k)) { if (memo.size > 900) memo.clear(); memo.set(k, f()); } return memo.get(k); };
    // Where the rock likes to be, the same through all layers, so that walls come to lie above each other.
    const rocky = (x, y) => { const u = x / 80, v = y / 80, a = Math.floor(u), b = Math.floor(v), e = t => t * t * (3 - 2 * t), p = e(u - a), q = e(v - b), h = (i, j) => w.H(i, j, 7777, 97); return (h(a, b) * (1 - p) + h(a + 1, b) * p) * (1 - q) + (h(a, b + 1) * (1 - p) + h(a + 1, b + 1) * p) * q; };
    // The walls of one cube-layer: one side of every stretch of track.
    const walls = (i, j, k) => once(`w${i},${j},${k}`, () => {
      const L = w.lines(i, j, k), P = L.P, T = L.tris, side = new Map(), key = (a, b) => a < b ? a * 1000 + b : b * 1000 + a;
      T.forEach((t, n) => { for (const [a, b] of [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]]) { const e = key(a, b); side.has(e) ? side.get(e).push(n) : side.set(e, [n]); } });
      const rail = new Set([...L.E.values()].map(e => key(e.a, e.b))), on = new Set();
      const edges = n => { const t = T[n]; return [key(t[0], t[1]), key(t[1], t[2]), key(t[2], t[0])]; };
      const want = n => open(n) * 0.12 + rocky(T[n].reduce((q, a) => q + P[a].x / 3, 0), T[n].reduce((q, a) => q + P[a].y / 3, 0));
      const open = n => edges(n).filter(e => rail.has(e) && !(side.get(e) || []).some(m => on.has(m))).length;
      for (const e of [...rail].sort((a, b) => a - b)) {                          // one side of every stretch of track
        const two = side.get(e) || []; if (two.some(n => on.has(n)) || !two.length) continue;
        on.add(two.slice().sort((a, b) => want(b) - want(a))[0]);
      }
      return { L, on, side, rail, edges };
    });
    const inside = (t, P, x, y) => { const s = [0, 1, 2].map(q => { const A = P[t[q]], B = P[t[(q + 1) % 3]]; return (B.x - A.x) * (y - A.y) - (B.y - A.y) * (x - A.x); }); return s.every(v => v >= -1e-6) || s.every(v => v <= 1e-6); };
    // Which of them stand on rock below, and the ribs that hold the others.
    const solid = (i, j, k) => once(`s${i},${j},${k}`, () => {
      const { L, on, side, rail, edges } = walls(i, j, k), P = L.P, T = L.tris, under = walls(i, j, k - 1), stand = new Set();
      for (const n of on) {                                                       // seven places in a triangle: rock under two of them will do
        const [A, B, D] = T[n].map(a => P[a]); let c = 0;
        for (const [p, q] of [[1 / 3, 1 / 3], [0.6, 0.2], [0.2, 0.6], [0.2, 0.2], [0.45, 0.45], [0.1, 0.45], [0.45, 0.1]]) { const x = p * A.x + q * B.x + (1 - p - q) * D.x, y = p * A.y + q * B.y + (1 - p - q) * D.y; for (const m of under.on) if (inside(under.L.tris[m], under.L.P, x, y)) { c++; break; } }
        if (c >= 2) stand.add(n);
      }
      const near = n => edges(n).flatMap(e => (side.get(e) || []).filter(m => m !== n).map(m => ({ m, c: rail.has(e) ? 5 : 1 })));
      // Join every piece to a column.
      const held = new Set(), fill = q => { while (q.length) { const n = q.pop(); if (held.has(n)) continue; held.add(n); for (const { m } of near(n)) if (on.has(m) && !held.has(m)) q.push(m); } };
      const H2 = S / 2, has = (t, x, y) => inside(t, P, x, y);
      const posts = [], foot = new Map(), ribs = [], mid = n => ({ x: T[n].reduce((q, a) => q + P[a].x / 3, 0), y: T[n].reduce((q, a) => q + P[a].y / 3, 0) });
      const gate = (a, b) => { const e = T[a].filter(q => T[b].includes(q)); return { x: (P[e[0]].x + P[e[1]].x) / 2, y: (P[e[0]].y + P[e[1]].y) / 2 }; }; for (let a = 0; a < 3; a++) for (let b = 0; b < 3; b++) T.forEach((t, n) => { if (has(t, i * S + a * H2, j * S + b * H2)) { posts.push(n); foot.set(n, { x: i * S + a * H2, y: j * S + b * H2 }); } });
      const root = new Set(posts);
      for (const n of root) if (on.has(n)) { ribs.push([mid(n), foot.get(n)]); fill([n]); }
      for (const n of stand) fill([n]);
      for (const n of [...on].sort((a, b) => a - b)) if (!held.has(n)) {
        const d = new Map([[n, 0]]), from = new Map(), done = new Set(); let hit = -1;
        while (hit < 0) {
          let a = -1; for (const [m, v] of d) if (!done.has(m) && (a < 0 || v < d.get(a))) a = m;
          if (a < 0) break; done.add(a); if (held.has(a) || root.has(a)) { hit = a; break; }
          for (const { m, c } of near(a)) { const v = d.get(a) + (on.has(m) ? 0.01 : c); if (v < (d.get(m) ?? 1e9)) { d.set(m, v); from.set(m, a); } }
        }
        if (hit >= 0) { if (root.has(hit) && !held.has(hit)) ribs.push([foot.get(hit), mid(hit)]); held.add(hit); }
        for (let a = hit, b; a >= 0 && (b = from.get(a)) !== undefined; a = b) { const g = gate(a, b); ribs.push([mid(a), g], [g, mid(b)]); if (!on.has(b)) held.add(b); }
        fill([n]);
      }
      return { L, on, stand, ribs };
    });
    // For one layer, over one cube's grid (one row wider on each side): the height of the layer's surface,
    // and how far inside the rock triangles each place is (minus: outside).
    const G = N + 2, flat = (i, j, k) => once(`f${i},${j},${k}`, () => {
      const h = new Float32Array(G * G).fill(GAP * k), v = new Float32Array(G * G).fill(0.5), ins = new Uint8Array(G * G), far = new Float32Array(G * G).fill(CAP), x0 = i * S - C, y0 = j * S - C;
      const rim = new Map(), rim2 = new Map(), bones = [], in2 = new Uint8Array(G * G), leg = new Float32Array(G * G).fill(CAP);
      for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) {
        const { L, on, stand, ribs } = solid(i + a, j + b, k), P = L.P; bones.push(...ribs);
        L.tris.forEach((t, n) => {
          const [A, B, D] = t.map(q => P[q]), lx = Math.min(A.x, B.x, D.x), hx = Math.max(A.x, B.x, D.x), ly = Math.min(A.y, B.y, D.y), hy = Math.max(A.y, B.y, D.y);
          if (hx < x0 - CAP || lx > x0 + G * C + CAP || hy < y0 - CAP || ly > y0 + G * C + CAP) return;
          for (const [set, to] of [[on, rim], [stand, rim2]]) if (set.has(n)) for (const [p, q] of [[A, B], [B, D], [D, A]]) { const e = p.id < q.id ? p.id + '|' + q.id : q.id + '|' + p.id; to.has(e) ? to.set(e, null) : to.set(e, [p, q]); }
          const det = (B.y - D.y) * (A.x - D.x) + (D.x - B.x) * (A.y - D.y);
          for (let y = Math.max(0, Math.ceil((ly - y0) / C)); y < G && y * C + y0 <= hy; y++) for (let x = Math.max(0, Math.ceil((lx - x0) / C)); x < G && x * C + x0 <= hx; x++) {
            const X = x * C + x0, Y = y * C + y0, p = ((B.y - D.y) * (X - D.x) + (D.x - B.x) * (Y - D.y)) / det, q = ((D.y - A.y) * (X - D.x) + (A.x - D.x) * (Y - D.y)) / det, r = 1 - p - q;
            if (p < -1e-9 || q < -1e-9 || r < -1e-9) continue;
            h[y * G + x] = p * A.z + q * B.z + r * D.z; v[y * G + x] = p * A.h + q * B.h + r * D.h; if (on.has(n)) ins[y * G + x] = 1; if (stand.has(n)) in2[y * G + x] = 1;
          }
        });
      }
      const near = (e, far) => {
        const [A, B] = e, ux = B.x - A.x, uy = B.y - A.y, l2 = ux * ux + uy * uy;
        const lx = Math.max(0, Math.ceil((Math.min(A.x, B.x) - CAP - x0) / C)), hx = Math.min(G - 1, Math.floor((Math.max(A.x, B.x) + CAP - x0) / C)), ly = Math.max(0, Math.ceil((Math.min(A.y, B.y) - CAP - y0) / C)), hy = Math.min(G - 1, Math.floor((Math.max(A.y, B.y) + CAP - y0) / C));
        for (let y = ly; y <= hy; y++) for (let x = lx; x <= hx; x++) { const X = x * C + x0 - A.x, Y = y * C + y0 - A.y, t = Math.max(0, Math.min(1, (X * ux + Y * uy) / l2)), q = Math.hypot(X - t * ux, Y - t * uy), m = y * G + x; if (q < far[m]) far[m] = q; }
      };
      for (const e of rim.values()) if (e) near(e, far); for (const e of rim2.values()) if (e) near(e, leg);
      const rib = new Float32Array(G * G).fill(CAP); for (const e of bones) near(e, rib);
      for (let m = 0; m < G * G; m++) { if (!in2[m]) leg[m] = -leg[m]; if (!ins[m]) far[m] = -far[m]; far[m] = Math.max(far[m], 9 - rib[m]); }
      return { h, v, a: far, leg };
    });
    // Rock (above 0) or cave (below 0) on the grid of one cube-layer, with some rows more underneath.
    const H3 = NZ + 2 + LOW, grid = (i, j, k) => {
      const d = new Float32Array(G * G * H3), x0 = i * S - C, y0 = j * S - C, z0 = GAP * k - GAP / 2 - C * (1 + LOW);
      const lay = [-2, -1, 0, 1].map(e => flat(i, j, k + e)), sx = [], sy = [], sz = [];
      for (let q = 0; q < G; q++) { const X = x0 + q * C, Y = y0 + q * C; sx.push(Math.sin(X * 0.29 + 1.3 * Math.sin(X * 0.11))); sy.push(Math.sin(Y * 0.31 + 1.3 * Math.sin(Y * 0.13))); }
      for (let q = 0; q < H3; q++) { const Z = z0 + q * C; sz.push(Math.sin(Z * 0.37 + Math.sin(Z * 0.17))); }
      for (let y = 0; y < G; y++) for (let x = 0; x < G; x++) {
        const X = x0 + x * C, Y = y0 + y * C, m = y * G + x, col = R - Math.hypot(X - Math.round(X / S * 2) * S / 2, Y - Math.round(Y / S * 2) * S / 2);
        for (let q = 0; q < H3; q++) {
          const Z = z0 + q * C, rough = 1.0 * (sx[x] * sz[q] + sy[y] * sz[q] * 0.6 + sx[x] * sy[y] * 0.6); let v = col;
          for (let e = 0; e < 4; e++) {
            const L = lay[e], up = Z - L.h[m], a = L.a[m];
            const b = Math.min(a, 4 + 7 * L.v[m] * L.v[m] - up, up + DOWN + 0.25 * Math.min(a, 12));
            if (b > v) v = b;
            if (e) { const B = lay[e - 1], f = Math.min(L.leg[m] - 1.5, L.h[m] - Z, Z - B.h[m] + 8); if (f > v) v = f; }   // a wall that stands on the rock below
          }
          d[(q * G + y) * G + x] = v + rough;
        }
      }
      // Room for the cart along every track near here.
      for (let e = -2; e < 2; e++) for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) for (const s of w.track(i + a, j + b, k + e)) for (let n = 0; n + 1 < s.pts.length; n++) {
        const p = s.pts[n], q = s.pts[n + 1];
        const lx = Math.max(0, Math.ceil((Math.min(p.x, q.x) - 7 - x0) / C)), hx = Math.min(G - 1, Math.floor((Math.max(p.x, q.x) + 7 - x0) / C)); if (lx > hx) continue;
        const ly = Math.max(0, Math.ceil((Math.min(p.y, q.y) - 7 - y0) / C)), hy = Math.min(G - 1, Math.floor((Math.max(p.y, q.y) + 7 - y0) / C)); if (ly > hy) continue;
        const lz = Math.max(0, Math.ceil((Math.min(p.z, q.z) - 5 - z0) / C)), hz = Math.min(H3 - 1, Math.floor((Math.max(p.z, q.z) + 9 - z0) / C));
        const ux = q.x - p.x, uy = q.y - p.y, l2 = ux * ux + uy * uy || 1;
        for (let y = ly; y <= hy; y++) for (let x = lx; x <= hx; x++) {
          const X = x0 + x * C - p.x, Y = y0 + y * C - p.y, t = Math.max(0, Math.min(1, (X * ux + Y * uy) / l2)), side = Math.hypot(X - t * ux, Y - t * uy) - 3.5, zt = p.z + (q.z - p.z) * t;
          for (let c = lz; c <= hz; c++) { const Z = z0 + c * C - zt, fall = (p.z - q.z) * (p.z - q.z) / l2, lean = 1 / Math.sqrt(1 + fall), o = Math.max(side, (Z - 5) * lean, (-2.2 - Z) * lean), m = (c * G + y) * G + x; if (o < d[m]) d[m] = o; }
        }
      }
      // Crumbs left by the cutting, loose in the air, are taken away.
      const seen = new Uint8Array(d.length), A2 = G * G;
      for (let m = 0; m < d.length; m++) if (d[m] > 0 && !seen[m]) {
        const st = [m], all = []; seen[m] = 1; let edge = false;
        while (st.length) { const c = st.pop(); all.push(c); const x = c % G, y = Math.floor(c / G) % G, z = Math.floor(c / A2); if (!x || !y || !z || x === G - 1 || y === G - 1 || z === H3 - 1) { edge = true; }
          for (const [ok, q] of [[x > 0, c - 1], [x < G - 1, c + 1], [y > 0, c - G], [y < G - 1, c + G], [z > 0, c - A2], [z < H3 - 1, c + A2]]) if (ok && d[q] > 0 && !seen[q]) { seen[q] = 1; st.push(q); } }
        if (!edge && all.length < 40) for (const c of all) d[c] = -0.4;
      }
      const at = (X, Y, Z) => {
        const fx = (X - x0) / C, fy = (Y - y0) / C, fz = (Z - z0) / C, x = Math.max(0, Math.min(G - 2, Math.floor(fx))), y = Math.max(0, Math.min(G - 2, Math.floor(fy))), z = Math.floor(fz); if (z < 0 || z > H3 - 2) return 0;
        const u = fx - x, v = fy - y, o = fz - z, g = (a, b, c) => d[((z + c) * G + y + b) * G + x + a];
        return ((g(0, 0, 0) * (1 - u) + g(1, 0, 0) * u) * (1 - v) + (g(0, 1, 0) * (1 - u) + g(1, 1, 0) * u) * v) * (1 - o) + ((g(0, 0, 1) * (1 - u) + g(1, 0, 1) * u) * (1 - v) + (g(0, 1, 1) * (1 - u) + g(1, 1, 1) * u) * v) * o;
      };
      return { d, G, H3, x0, y0, z0, at };
    };
    // The skin of the rock (surface nets): one corner per cell that the surface runs through.
    const skin = g => {
      const { d, x0, y0, z0 } = g, id = new Int32Array(G * G * H3).fill(-1), pos = [], idx = [], o = [0, 1, G, G + 1, G * G, G * G + 1, G * G + G, G * G + G + 1];
      const E = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
      for (let z = LOW; z < H3 - 1; z++) for (let y = 0; y < G - 1; y++) for (let x = 0; x < G - 1; x++) {
        const m = (z * G + y) * G + x; let bits = 0; for (let c = 0; c < 8; c++) if (d[m + o[c]] > 0) bits |= 1 << c; if (!bits || bits === 255) continue;
        let sx = 0, sy = 0, sz = 0, n = 0;
        for (const [a, b] of E) { if ((bits >> a & 1) === (bits >> b & 1)) continue; const t = d[m + o[a]] / (d[m + o[a]] - d[m + o[b]]); sx += (a & 1) + ((b & 1) - (a & 1)) * t; sy += (a >> 1 & 1) + ((b >> 1 & 1) - (a >> 1 & 1)) * t; sz += (a >> 2) + ((b >> 2) - (a >> 2)) * t; n++; }
        id[m] = pos.length / 3; pos.push(x0 + (x + sx / n) * C, z0 + (z + sz / n) * C, -(y0 + (y + sy / n) * C));
      }
      const quad = (a, b, c, e, f) => { if (a < 0 || b < 0 || c < 0 || e < 0) return; f ? idx.push(a, b, c, a, c, e) : idx.push(a, c, b, a, e, c); };
      for (let z = LOW + 1; z < H3 - 1; z++) for (let y = 1; y < G - 1; y++) for (let x = 1; x < G - 1; x++) {
        const m = (z * G + y) * G + x, s = d[m] > 0;
        if (s !== d[m + 1] > 0) quad(id[m - G - G * G], id[m - G * G], id[m], id[m - G], s);
        if (s !== d[m + G] > 0) quad(id[m - 1 - G * G], id[m - G * G], id[m], id[m - 1], !s);
        if (s !== d[m + G * G] > 0) quad(id[m - 1 - G], id[m - G], id[m], id[m - 1], s);
      }
      return { pos: new Float32Array(pos), idx: new Uint32Array(idx) };
    };
    // What holds the track up, every 6 m: a wall beside it, rock below it, or nothing.
    const supports = (i, j, k, g) => {
      const out = []; for (const s of w.track(i, j, k)) for (const [q0, q1] of s.gap ? [[0, s.gap[0]], [s.gap[1], s.pts.length - 1]] : [[0, s.pts.length - 1]]) {
        let due = 1;
        for (let q = q0; q < q1; q++) {
          const a = s.pts[q], b = s.pts[q + 1], l = Math.hypot(b.x - a.x, b.y - a.y) || 1, nx = -(b.y - a.y) / l, ny = (b.x - a.x) / l;
          for (; due < l; due += 6) {
            const t = due / l, x = a.x + (b.x - a.x) * t, y = a.y + (b.y - a.y) * t, z = a.z + (b.z - a.z) * t; if (x < i * S || x >= (i + 1) * S || y < j * S || y >= (j + 1) * S) continue;
            let wall = 0, down = 0; for (let r = 2.5; r <= 7 && !wall; r += 0.75) for (const f of w.H(i, j, k, 95, Math.round(x)) < 0.5 ? [1, -1] : [-1, 1]) if (!wall && g.at(x + nx * r * f, y + ny * r * f, z - 1.6) > 0) wall = r * f;
            for (let r = 0.8; r <= 16.5 && !down; r += 0.8) if (g.at(x, y, z - r) > 0) down = r;
            out.push({ x, y, z, nx, ny, wall, down, s: s.id });
          } due -= l;
        }
      }
      return out;
    };
    return { solid, flat, grid, skin, supports, C, N, NZ, LOW };
  }
  if (typeof module !== 'undefined') module.exports = { Rock }; else root.RockSketch = { Rock };
})(typeof self !== 'undefined' ? self : globalThis);
