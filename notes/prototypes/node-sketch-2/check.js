// node check.js [cubes per side] [seeds] [first seed]: counts what holds and what breaks, over many seeds.
const { World, S } = require('./gen.js');
const n = +process.argv[2] || 4, seeds = +process.argv[3] || 20, K = 4, first = +process.argv[4] || 1;
const T = {}, add = (k, v = 1) => T[k] = (T[k] || 0) + v, top = (k, v) => T[k] = Math.max(T[k] ?? -1e9, v), low = (k, v) => T[k] = Math.min(T[k] ?? 1e9, v);
const t0 = Date.now(); let ms = 0;
const rides = [];
for (let sd = first; sd < first + seeds; sd++) {
  const w = World(sd), all = [], t1 = process.hrtime.bigint();
  for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) for (let k = 0; k < K; k++) all.push(...w.track(i, j, k).map(s => ({ ...s, c: [i, j, k] })));
  ms += Number(process.hrtime.bigint() - t1) / 1e6;
  for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) for (let k = 0; k < K; k++) {
    const L = w.lines(i, j, k); add('cube-layers'); add('heights ' + (L.loosen === 1 ? 'a: all limits kept' : L.loosen < 1.5 ? 'b: loosened under half' : L.loosen < 4 ? 'c: loosened up to 4 times' : 'd: more')); add('doors with no way', L.lost.length); add('doors', L.paths.length + L.lost.length);
    for (const nd of L.nodes.values()) add('point: ' + nd.type);
    for (const e of L.E.values()) { add('edges'); if (e.lanes.length > 1) add('double track'); if (e.A.z + e.off0 <= e.B.z + e.off1) add('edges not falling'); }
    add('drops', L.M0); add('drops without a line', L.bare.length); for (let m = 0; m < L.M0; m++) if (L.adj[m].length !== (L.dr ? 1 : 2)) add('drop without its spokes');
    const deg = new Map(); for (const e of L.E.values()) for (const p of [e.a, e.b]) deg.set(p, (deg.get(p) || 0) + 1); for (const v of deg.values()) add('connections: ' + v);
  }
  const grid = new Map();
  for (const s of all) {
    for (let q = 0; q + 1 < s.pts.length; q++) {
      const a = s.pts[q], b = s.pts[q + 1], l = Math.hypot(b.x - a.x, b.y - a.y), m = (b.z - a.z) / l; add('metres', l); if (m > 0.002 && !s.gap) { add('metres rising', l); top('steepest rise', m); } if (!s.gap) top('steepest fall deg', Math.atan(-m) * 57.3);
      if (q && !s.gap) { const c = s.pts[q - 1], m0 = (a.z - c.z) / Math.hypot(a.x - c.x, a.y - c.y), cv = Math.abs(m - m0) / l / (1 + m * m) ** 1.5; if (m < m0) top('tightest crest 1/R', cv); }
    }
    if (s.type === 'line') { add('lines'); if (s.plunge) { add('plunges'); let m = 0; for (let q = 1; q < s.pts.length; q++) m = Math.max(m, (s.pts[q - 1].z - s.pts[q].z) / Math.hypot(s.pts[q].x - s.pts[q - 1].x, s.pts[q].y - s.pts[q - 1].y)); add('plunge ' + (m > 0.62 ? 'over 32 deg' : m > 0.42 ? '23 to 32 deg' : 'under 23 deg')); } if (s.tipped) { add('straights past the limit'); add('past the limit by ' + (s.e.prof.f < 1.5 ? 'a: under half' : s.e.prof.f < 3 ? 'b: up to 3 times' : 'c: more')); } if (s.gap) add('jumps'); }
    else { add('bends'); add('bends ' + (s.r >= 18 ? 'a 18+' : s.r >= 12 ? 'b 12-18' : s.r >= 8 ? 'c 8-12' : 'd under 8')); low('least radius', s.r); if (s.r < 18) add('tight at ' + s.kind); }
    for (let q = 0; q < s.pts.length; q++) { const p = s.pts[q], g = Math.floor(p.x / 4) + ',' + Math.floor(p.y / 4); if (!grid.has(g)) grid.set(g, []); grid.get(g).push({ p, s }); }
  }
  const bad = new Set(), close = new Set();
  for (const [g, L] of grid) {
    const [gx, gy] = g.split(',').map(Number);
    for (let a = 0; a < 2; a++) for (let b = a ? -1 : 0; b < 2; b++) for (const P of L) for (const Q of grid.get((gx + a) + ',' + (gy + b)) || []) {
      if (P.s === Q.s || P.s.e && P.s.e === Q.s.e) continue;
      const h = Math.hypot(P.p.x - Q.p.x, P.p.y - Q.p.y), v = Math.abs(P.p.z - Q.p.z); if (h > 3 || v > 4.5) continue;
      const share = P.s.ends.some(e => Q.s.ends.includes(e)), key = [P.s.id, Q.s.id].sort().join('#');
      if (!share) bad.add(key + '|' + P.s.c + '|' + Q.s.c); else if (P.s.type === 'line' && Q.s.type === 'line' && h < 2.4) close.add(key);
    }
  }
  add('tracks through each other', bad.size); add('lines too close past a switch', close.size);
  if (sd < first + 2) for (const b of [...bad].slice(0, 4)) console.log('  hit', b);
  // Rides: from a drop down, a way taken by the seed at every switch, asking for cubes as they come.
  for (let r = 0; r < 20; r++) {
    let c = [r % 4, r >> 2, 0]; while (w.drains(...c)) c[2]++;
    const byFrom = new Map(), lineAt = new Map(), load = (i, j, k) => { const key = `${i},${j},${k}`; if (lineAt.has(key)) return; lineAt.set(key, 1); for (const s of w.track(i, j, k)) s.type === 'line' ? lineAt.set(s.id, s) : (byFrom.get(s.from) || byFrom.set(s.from, []).get(s.from)).push(s); };
    const near = id => { const [i, j, k] = id.split(':')[0].split(',').map(Number); for (const d of [[0, 0, 0], [1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, -1]]) load(i + d[0], j + d[1], k + d[2]); };
    const L = w.track(...c).find(s => s.type === 'line' && s.e.A.kind === 'drop'); let id = L.id, sp = 18, pm = null, len = 0, z0 = L.pts[0].z, z, choices = 0, pl = 0, x0 = L.pts[0];
    while (len < 5000) {
      near(id); const s = lineAt.get(id), nx = byFrom.get(id); if (!s || !nx) { add('rides stuck'); break; }
      const run = pts => { for (let q = 1; q < pts.length; q++) { const a = pts[q - 1], b = pts[q], l = Math.hypot(b.x - a.x, b.y - a.y) || 1e-6, m = (a.z - b.z) / l; if (pm && !s.gap) { const lift = (m - pm.m) / ((l + pm.l) / 2) * sp * sp / (1 + m * m); if (lift > 9.81) { add('ride: metres off the rails', l); if (!pm.off) { add('ride: times off the rails'); add('off at ' + (s.tipped ? 'a straight past the limit' : pts === s.pts ? 'a good straight' : 'a bend') + (q < 3 ? ', its start' : ''), 1); } } pm.off = lift > 9.81; } pm = { m, l, off: pm && pm.off }; sp = Math.sqrt(Math.max(36, sp * sp + 2 * l * (9.81 * m - 0.0017 * sp * sp))); top('ride: top speed', sp); add('ride: speed sum', sp * l); } };
      run(s.pts); len += s.e.len; z = s.pts.at(-1).z; if (s.plunge) pl++; if (nx.length > 1) choices++;
      const go = nx[Math.floor(w.plan(0, 0, 0).P[0].h * 1e6 + len * 7919) % nx.length]; run(go.pts); id = go.to;
      var e = s.pts.at(-1);
    }
    rides.push({ len, fall: (z0 - z) / len, choices, pl, away: Math.hypot(e.x - x0.x, e.y - x0.y) });
  }
}
T['ms per cube-layer'] = ms / T['cube-layers']; T['rides'] = rides.length;
const mean = f => rides.reduce((s, r) => s + f(r), 0) / rides.length;
T['ride: average fall deg'] = Math.atan(mean(r => r.fall)) * 57.3; T['ride: metres between choices'] = mean(r => r.len) / mean(r => r.choices); T['ride: metres between plunges'] = mean(r => r.len) / mean(r => r.pl); T['ride: straight line away after 5 km'] = mean(r => r.away);
T['tightest crest radius'] = 1 / T['tightest crest 1/R'];
for (const k of Object.keys(T).sort()) console.log(k.padEnd(38), +T[k].toFixed(3));
console.log('seconds', (Date.now() - t0) / 1000);
