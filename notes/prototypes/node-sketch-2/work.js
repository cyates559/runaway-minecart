// Background worker: turns one cube-layer into triangles to draw (track, timber, rock).
importScripts('gen.js', 'rock.js');
let seed = null, w, R;
onmessage = ({ data: q }) => {
  if (q.seed !== seed) { seed = q.seed; w = NodeSketch.World(seed); R = RockSketch.Rock(w); }
  const t0 = performance.now(), { i, j, k } = q, S = NodeSketch.S, lay = [], hot = [], rail = [], wood = [];
  const strip = (to, p, a, b, h) => { for (let n = 0; n + 1 < p.length; n++) { const c = (s, o) => to.push(s.x + s.nx * o, s.z + h, -(s.y + s.ny * o)), A = p[n], B = p[n + 1]; c(A, a); c(A, b); c(B, a); c(B, a); c(A, b); c(B, b); } };
  const beam = (to, a, b, wide, high) => {         // a box from a to b
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; const l = Math.hypot(...u) || 1; u = u.map(v => v / l);
    let s = Math.abs(u[2]) > 0.95 ? [1, 0, 0] : [u[1], -u[0], 0]; const sl = Math.hypot(...s); s = s.map(v => v / sl * wide / 2);
    const t = [s[1] * u[2] - s[2] * u[1], s[2] * u[0] - s[0] * u[2], s[0] * u[1] - s[1] * u[0]], tl = Math.hypot(...t) || 1, h = t.map(v => v / tl * high / 2);
    const c = []; for (const e of [a, b]) for (const [f, g] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) c.push([e[0] + s[0] * f + h[0] * g, e[2] + s[2] * f + h[2] * g, -(e[1] + s[1] * f + h[1] * g)]);
    for (const [p, q2, r, v] of [[0, 1, 2, 3], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]]) to.push(...c[p], ...c[q2], ...c[r], ...c[p], ...c[r], ...c[v]);
  };
  for (const s of w.track(i, j, k)) {
    const pts = s.pts.map((p, n) => { const a = s.pts[Math.max(0, n - 1)], b = s.pts[Math.min(s.pts.length - 1, n + 1)], l = Math.hypot(b.x - a.x, b.y - a.y) || 1; return { ...p, nx: -(b.y - a.y) / l, ny: (b.x - a.x) / l }; });
    for (const part of s.gap ? [pts.slice(0, s.gap[0] + 1), pts.slice(s.gap[1])] : [pts]) {
      strip(s.r < 18 ? hot : lay, part, -1.1, 1.1, -0.25); strip(rail, part, 0.4, 0.5, 0); strip(rail, part, -0.5, -0.4, 0);
      let due = 0.4; for (let n = 0; n + 1 < part.length; n++) { const A = part[n], B = part[n + 1], l = Math.hypot(B.x - A.x, B.y - A.y); for (; due < l; due += 1.5) { const t = due / l, x = A.x + (B.x - A.x) * t, y = A.y + (B.y - A.y) * t, z = A.z + (B.z - A.z) * t - 0.13; beam(wood, [x - A.nx * 0.9, y - A.ny * 0.9, z], [x + A.nx * 0.9, y + A.ny * 0.9, z], 0.28, 0.14); } due -= l; }
    }
  }
  const g = R.grid(i, j, k), rock = R.skin(g);
  for (const p of R.supports(i, j, k, g)) {
    const at = (o, z) => [p.x + p.nx * o, p.y + p.ny * o, p.z + z];
    if (p.wall) { const f = Math.sign(p.wall), to = p.wall + f * 0.9; beam(wood, at(-f * 1.2, -0.42), at(to, -0.42), 0.3, 0.32); beam(wood, at(-f * 0.9, -0.5), at(to, -0.9 - Math.abs(p.wall) * 0.8), 0.24, 0.24); }
    else if (p.down) for (const o of [-0.9, 0.9]) beam(wood, at(o, -0.3), at(o * 1.3, -p.down - 0.4), 0.3, 0.3);
    else beam(hot, at(-2.6, -0.42), at(2.6, -0.42), 0.5, 0.3);
  }
  const out = { key: q.key, epoch: q.epoch, ms: performance.now() - t0, lay: new Float32Array(lay), hot: new Float32Array(hot), rail: new Float32Array(rail), wood: new Float32Array(wood), pos: rock.pos, idx: rock.idx };
  postMessage(out, [out.lay.buffer, out.hot.buffer, out.rail.buffer, out.wood.buffer, out.pos.buffer, out.idx.buffer]);
};
