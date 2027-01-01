// node rockcheck.js [cubes per side] [seeds] [first seed]: what holds the track, how much is cave, whether rock floats.
const { World, S } = require('./gen.js'), { Rock } = require('./rock.js');
const n = +process.argv[2] || 2, seeds = +process.argv[3] || 2, first = +process.argv[4] || 1, K = 3, T = {}, add = (k, v = 1) => T[k] = (T[k] || 0) + v, top = (k, v) => T[k] = Math.max(T[k] || 0, v);
for (let sd = first; sd < first + seeds; sd++) {
  const w = World(sd), R = Rock(w), { NZ, LOW } = R; let X = R.N * n, Z = NZ * K, all = new Uint8Array(X * X * Z);
  for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) for (let k = 0; k < K; k++) {
    const t0 = performance.now(), g = R.grid(i, j, k), t1 = performance.now(), m = R.skin(g); add('ms field', t1 - t0); add('ms skin', performance.now() - t1); add('blocks'); add('triangles', m.idx.length / 3);
    const so = R.solid(i, j, k); add('rock triangles of the plan', so.on.size); add('plan triangles', so.L.tris.length); add('of these standing on rock', so.stand.size); add('ribs', so.ribs.length / 2);
    for (let z = 0; z < NZ; z++) for (let y = 0; y < R.N; y++) for (let x = 0; x < R.N; x++) { const v = g.d[((z + LOW + 1) * g.G + y + 1) * g.G + x + 1] > 0 ? 1 : 0; all[((k * NZ + z) * X + j * R.N + y) * X + i * R.N + x] = v; add('cells'); add('cells rock', v); }
    const near = new Map(); for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) for (let c = -1; c < 2; c++) for (const t of w.track(i + a, j + b, k + c)) for (const q of t.pts) { const e = Math.floor(q.x / 4) + ',' + Math.floor(q.y / 4); near.has(e) ? near.get(e).push([q, t.id]) : near.set(e, [[q, t.id]]); }
    const blocks = (x, y, z, id) => { for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) for (const [q, t] of near.get((Math.floor(x / 4) + a) + ',' + (Math.floor(y / 4) + b)) || []) if (t !== id && z - q.z > 0 && z - q.z < 3 && Math.hypot(x - q.x, y - q.y) < 1.5) return true; return false; };
    let run = 0, last = null; for (const p of R.supports(i, j, k, g)) { add('spots');
      let hit = false; if (p.wall) for (let o = 0; o <= 1; o += 0.2) hit = hit || blocks(p.x + p.nx * p.wall * o, p.y + p.ny * p.wall * o, p.z - 0.42, p.s) || blocks(p.x + p.nx * p.wall * o, p.y + p.ny * p.wall * o, p.z - 0.6 - Math.abs(p.wall) * 0.8 * o, p.s); else if (p.down) for (let o = 1; o < p.down; o += 1) hit = hit || blocks(p.x, p.y, p.z - o, p.s); if (hit) add('supports in the way of another track');
      const gone = f => { for (let d = 2.5; d < 30; d += 1.5) if (g.at(p.x + p.nx * d * f, p.y + p.ny * d * f, p.z + 1.5) > 0) return d; return 30; }, a = gone(1), b = gone(-1); let roof = 0; for (let d = 3; d < 12 && !roof; d++) if (g.at(p.x, p.y, p.z + d) > 0) roof = d; if (a < 8 && b < 8) add(roof ? 'seat: tunnel' : 'seat: slot, no roof'); else add(Math.max(a, b) >= 20 ? 'seat: open 20 m or more to a side' : 'seat: some room'); const how = p.wall ? 'wall' : p.down ? 'rock below' : 'nothing'; add('held by: ' + how); if (p.s !== last) { run = 0; last = p.s; } run = how === 'nothing' ? run + 6 : 0; if (run === 24) add('pieces with over 22 m of nothing'); if (run === 36) add('pieces with over 36 m of nothing'); }
  }
  // Rock that touches neither a side, the top nor the bottom of the checked space floats.
  const seen = new Uint8Array(all.length), A = X * X; let st = [];
  const go = () => { let c = 0; while (st.length) { const m = st.pop(); c++; const x = m % X, y = Math.floor(m / X) % X, z = Math.floor(m / A); for (const [ok, q] of [[x > 0, m - 1], [x < X - 1, m + 1], [y > 0, m - X], [y < X - 1, m + X], [z > 0, m - A], [z < Z - 1, m + A]]) if (ok && all[q] && !seen[q]) { seen[q] = 1; st.push(q); } } return c; };
  for (let m = 0; m < all.length; m++) { const x = m % X, y = Math.floor(m / X) % X, z = Math.floor(m / A); if (all[m] && !seen[m] && (!x || !y || !z || x === X - 1 || y === X - 1 || z === Z - 1)) { seen[m] = 1; st.push(m); } } go();
  for (let m = 0; m < all.length; m++) if (all[m] && !seen[m]) { seen[m] = 1; st.push(m); const c = go() * 64; add('floating pieces'); add(c > 500 ? 'floating over 500 m3' : 'floating crumbs'); top('largest floating m3', c); }
}
for (const k of Object.keys(T).sort()) console.log(k.padEnd(38), +T[k].toFixed(2));
console.log('cave share', (1 - T['cells rock'] / T.cells).toFixed(3), ' ms a block', ((T['ms field'] + T['ms skin']) / T.blocks).toFixed(0), ' triangles a block', (T.triangles / T.blocks).toFixed(0));
