// The page: the flat drawing (SVG), the 3D view (three.js) and the ride. Track comes from gen.js, rock from rock.js
// (made in the background by work.js).
{
const { World, S, GAP } = NodeSketch, { Rock } = RockSketch, $ = id => document.getElementById(id);
const COL = ['#1f78d1', '#e08a00', '#0c9a7b', '#8a4fd0'], LAY = [3, 2, 1, 0], HOT = '#e0203c';
let w, rk, n = 1, layer = 3, step = 2, shown = new Set(LAY), rock = true;
const STEPS = [
  ['Points', 'Squares are doors on the faces. Black discs are drops, three or four to a cube: arrow down, a line leaves for the layer below; arrow up, one arrives from above.'],
  ['Joined up', 'The points are joined into triangles, which never cross. So tracks can only meet at a point.'],
  ['Lines', 'One line for every door. A drop takes one line in and lets one or two out. No other point gets more than four connections, and a line prefers to cross another over joining it.'],
  ['Bends', 'The lines as track. Red is a bend tighter than 18 m.'],
  ['Rock', 'Every stretch of track has a wall on one side. Darkest: the wall goes all the way down and stands on rock of the layer below. Paler: there is no rock under it, so a bar joins it to a column (the dots). Everything else is open cave.']];
const cubes = () => { const o = []; for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) o.push([i, j]); return o; };
const press = (b, on) => b.setAttribute('aria-pressed', on);

function flat() {
  const Y = y => (n * S - y).toFixed(1), X = x => x.toFixed(1), o = [], col = COL[layer];
  const ln = (a, b, c, wd) => `<line x1="${X(a.x)}" y1="${Y(a.y)}" x2="${X(b.x)}" y2="${Y(b.y)}" stroke="${c}" stroke-width="${wd}" stroke-linecap="round" stroke-linejoin="round"/>`;
  const poly = (p, c, wd) => `<polyline points="${p.map(q => X(q.x) + ',' + Y(q.y)).join(' ')}" fill="none" stroke="${c}" stroke-width="${wd}" stroke-linecap="round" stroke-linejoin="round"/>`;
  const count = {}, add = k => count[k] = (count[k] || 0) + 1; let red = 0, all = 0, dbl = 0;
  for (const [i, j] of cubes()) {
    const L = w.lines(i, j, layer), P = L.P;
    if (step === 4) { const so = rk.solid(i, j, layer); for (const t of so.on) o.push(`<polygon points="${L.tris[t].map(a => X(P[a].x) + ',' + Y(P[a].y)).join(' ')}" fill="var(${so.stand.has(t) ? '--deep' : '--stone'})"/>`); for (const [a, b] of so.ribs) o.push(ln(a, b, 'var(--stone)', 16)); for (let a = 0; a < 3; a++) for (let b = 0; b < 3; b++) o.push(`<circle cx="${(i + a / 2) * S}" cy="${(n - j - b / 2) * S}" r="22" fill="var(--stone)"/>`); }
    if (step === 1 || step === 2) { const seen = new Set(); L.adj.forEach((v, a) => v.forEach(b => { if (!seen.has(b + '>' + a)) { seen.add(a + '>' + b); o.push(ln(P[a], P[b], step === 1 ? 'var(--soft)' : 'var(--line)', step === 1 ? 1.5 : 0.8)); } })); }
    if (step === 2) for (const e of L.E.values()) {
      for (const l of e.lanes) { const ox = -e.u.y * l * 3.5, oy = e.u.x * l * 3.5; o.push(ln({ x: e.A.x + ox, y: e.A.y + oy }, { x: e.B.x + ox, y: e.B.y + oy }, col, 5)); }
      const x = (e.A.x + e.B.x) / 2, y = (e.A.y + e.B.y) / 2; o.push(`<path d="M-8,-7L8,0L-8,7Z" fill="var(--ink)" transform="translate(${X(x)},${Y(y)}) rotate(${-Math.atan2(e.u.y, e.u.x) * 57.296})"/>`);
    }
    for (const e of L.E.values()) if (e.lanes.length > 1) dbl++;
    for (const nd of L.nodes.values()) add(nd.type);
  }
  const bends = [];
  for (const [i, j] of cubes()) for (const s of w.track(i, j, layer)) {
    if (s.type === 'bend') { all++; if (s.r < 18) red++; }
    if (step >= 3) s.type === 'bend' ? bends.push(poly(s.pts, s.r < 18 ? HOT : col, 4)) : s.gap ? (o.push(poly(s.pts.slice(0, s.gap[0] + 1), col, 4)), o.push(poly(s.pts.slice(s.gap[1]), col, 4))) : o.push(poly(s.pts, col, 4));
  }
  o.push(...bends);
  for (const [i, j] of cubes()) {
    const L = w.lines(i, j, layer);
    L.P.slice(0, L.graphN).forEach((p, a) => {
      const x = X(p.x), y = Y(p.y), nd = L.nodes.get(a);
      if (p.kind === 'door') o.push(`<rect x="${p.x - 7}" y="${n * S - p.y - 7}" width="14" height="14" fill="var(--bg)" stroke="var(--ink)" stroke-width="3"/>`);
      else if (p.kind === 'drop') o.push(`<circle cx="${x}" cy="${y}" r="15" fill="var(--ink)"/><path d="${L.dr ? 'M-7,-5H7L0,8Z' : 'M-7,5H7L0,-8Z'}" fill="var(--bg)" transform="translate(${x},${y})"/>`);
      else if (step < 2) o.push(`<circle cx="${x}" cy="${y}" r="5" fill="var(--ink)"/>`);
      if ((step === 2 || step === 3) && nd && (nd.type === 'level crossing' || nd.type === 'bridge')) o.push(`<text x="${x}" y="${+y - 24}" text-anchor="middle" stroke="var(--rock)" stroke-width="5" paint-order="stroke" font-size="17">${nd.type === 'bridge' ? 'over and under' : 'level crossing'}</text>`);
    });
    o.push(`<rect x="${i * S}" y="${(n - 1 - j) * S}" width="${S}" height="${S}" fill="none" stroke="var(--ink)" stroke-width="2" opacity=".55"/>`);
  }
  $('flat').setAttribute('viewBox', `-20 -20 ${n * S + 40} ${n * S + 40}`); $('flat').innerHTML = o.join('');
  $('say').textContent = STEPS[step][1];
  const c = k => count[k] || 0, pl = (v, s) => v + ' ' + s + (v === 1 ? '' : 's');
  $('now').innerHTML = `This layer: ${pl(c('split') + c('merge') + c('junction'), 'switch').replace('switchs', 'switches')}, ${pl(c('level crossing'), 'level crossing')}, ${pl(c('bridge'), 'over-and-under')}, ${pl(dbl, 'stretch').replace('stretchs', 'stretches')} side by side, and <b>${red} of ${all} bends tighter than 18 m</b>.`;
}

let T = null;                                   // the 3D view, if three.js loaded
function deep() {
  const canvas = $('deep'), R = new THREE.WebGLRenderer({ canvas, antialias: true }), scene = new THREE.Scene(), cam = new THREE.PerspectiveCamera(50, 1, 0.5, 6000);
  const orbit = new THREE.OrbitControls(cam, canvas), groups = new Map(), V = p => new THREE.Vector3(p.x, p.z, -p.y);
  const hemi = new THREE.HemisphereLight(0xffffff, 0x6a7275, 0.85); scene.add(hemi); const sun = new THREE.DirectionalLight(0xffffff, 0.6); sun.position.set(1, 2, 0.6); scene.add(sun);
  const mat = (c, o) => new THREE.MeshPhongMaterial({ color: c, side: THREE.DoubleSide, flatShading: true, shininess: 0, specular: 0, ...o }), cutAt = new THREE.Plane(new THREE.Vector3(0, 0, -1), 0);
  const M = { lay: COL.map(c => mat(c)), hot: mat(HOT), gravel: mat('#5c564e'), iron: mat('#3d464a'), rail: mat('#8d979a'), wood: mat('#7a5a3c'), rock: mat('#8f9694', { clippingPlanes: [cutAt] }), box: new THREE.LineBasicMaterial({ color: '#7c878a' }) };
  R.localClippingEnabled = true; const lamp = new THREE.PointLight(0xfff0d8, 0, 130, 1.6); scene.add(lamp);
  const pal = k => ((k % 4) + 4) % 4;
  // Blocks (one layer of one cube) are asked of the worker, nearest first, and come back as triangles.
  const worker = new Worker('work.js'), asked = new Set(), made = []; let epoch = 0, busy = false, todo = [];
  worker.onerror = e => { $('dig').textContent = 'The rock could not be made here: ' + (e.message || 'no background worker'); };
  const ask = () => { if (busy) return; const c = todo.find(c => !groups.has(c.join()) && !asked.has(c.join())); if (!c) { $('dig').textContent = ''; return; } busy = true; asked.add(c.join()); worker.postMessage({ seed: w.seed, i: c[0], j: c[1], k: c[2], key: c.join(), epoch }); if (!run) $('dig').textContent = `Making rock: ${groups.size + 1} of ${todo.length}`; };
  worker.onmessage = ({ data: q }) => {
    busy = false; asked.delete(q.key);
    if (q.epoch === epoch && todo.some(c => c.join() === q.key)) {
      const [i, j, k] = q.key.split(',').map(Number), g = new THREE.Group(), mesh = (pos, m, idx) => { const b = new THREE.BufferGeometry(); b.setAttribute('position', new THREE.BufferAttribute(pos, 3)); if (idx) b.setIndex(new THREE.BufferAttribute(idx, 1)); b.computeBoundingSphere(); const o = new THREE.Mesh(b, m); if (pos.length) g.add(o); return o; };
      mesh(q.lay, M.lay[pal(k)]); g.bed = g.children[0]; g.k = k; mesh(q.hot, M.hot); mesh(q.rail, M.rail); mesh(q.wood, M.wood); g.rock = mesh(q.pos, M.rock, q.idx);
      const e = new THREE.LineSegments(new THREE.EdgesGeometry(new THREE.BoxGeometry(S, GAP, S)), M.box); e.position.set((i + 0.5) * S, k * GAP, -(j + 0.5) * S); g.add(e); g.frame = e;
      groups.set(q.key, g); scene.add(g); made.push(q.ms); dress();
    }
    ask();
  };
  const drop = (key, g) => { scene.remove(g); g.traverse(o => { if (o.geometry) o.geometry.dispose(); }); groups.delete(key); };
  const want3 = list => { todo = list; const keep = new Set(list.map(String)); for (const [key, g] of [...groups]) if (!keep.has(key)) drop(key, g); ask(); };
  const dress = () => { groups.forEach((g, key) => { const k = +key.split(',')[2]; g.visible = !!run || shown.has(k); g.rock.visible = !!run || rock; g.frame.visible = !run; if (g.bed) g.bed.material = run ? M.gravel : M.lay[pal(k)]; }); cart.visible = !!run; cutAt.constant = run ? 1e6 : -($('cut').value / 100) * n * S * 1.02 + 4; };
  const cart = new THREE.Group(); for (const [x, y, z, a, b, c] of [[0, -0.95, -1.5, 1.5, 0.75, 0.08], [-0.74, -0.95, -0.7, 0.08, 0.75, 1.6], [0.74, -0.95, -0.7, 0.08, 0.75, 1.6], [0, -1.28, -0.7, 1.5, 0.08, 1.6]]) { const o = new THREE.Mesh(new THREE.BoxGeometry(a, b, c), M.iron); o.position.set(x, y, z); cart.add(o); } scene.add(cam); cam.add(cart); cart.visible = false;
  let run = null;
  function paint() {
    const night = getComputedStyle(document.body).backgroundColor, rgb = night.match(/[\d.]+/g).map(Number), dark = rgb[0] < 100;
    scene.background = new THREE.Color(run ? '#1b2022' : dark ? '#23292b' : '#e3e6e5'); scene.fog = run ? new THREE.Fog('#1b2022', 30, 380) : null; hemi.intensity = run ? 0.42 : 0.85; sun.intensity = run ? 0.22 : 0.6; lamp.intensity = run ? 0.9 : 0;
  }
  function reset(keep) { epoch++; for (const [k, g] of [...groups]) drop(k, g); want3(LAY.flatMap(k => cubes().map(([i, j]) => [i, j, k]))); dress(); if (!keep) home(); }
  function home() { const c = n * S / 2; orbit.target.set(c, GAP * 1.2, -c); cam.position.set(c + n * S * 0.24, GAP * 1.5 + n * S * 0.34, -c + n * S * 0.6); orbit.update(); }
  // The ride: along one piece after another, making cubes as it reaches them.
  function start() {
    let c = null; for (const k of LAY) for (const [i, j] of cubes()) if (!c && !w.drains(i, j, k)) c = [i, j, k];
    const s = w.track(...c).find(q => q.type === 'line' && q.e.A.kind === 'drop');
    run = { s, q: 0, t: 0, c, v: 14, far: 0, lines: new Map(), from: new Map(), got: new Set(), next: null, want: 0, was: 0 }; near(); choose(); orbit.enabled = false; $('ride').style.display = 'flex'; paint(); dress();
  }
  function stop() { run = null; orbit.enabled = true; $('ride').style.display = 'none'; paint(); reset(); }
  function near() {
    const [i, j, k] = run.c;
    for (const d of [[0, 0, 0], [1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, -1]]) { const a = [i + d[0], j + d[1], k + d[2]], key = a.join(); if (run.got.has(key)) continue; run.got.add(key); for (const s of w.track(...a)) { s.cube = a; if (s.type === 'line') run.lines.set(s.id, s); else { if (!run.from.has(s.from)) run.from.set(s.from, []); run.from.get(s.from).push(s); } } }
    around();
  }
  function around() {                            // the blocks within sight of the cart, nearest first
    const p = run.s.pts[run.q], [, , k] = run.c, o = [];
    for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) { const i = run.c[0] + a, j = run.c[1] + b, d = Math.hypot(Math.max(0, i * S - p.x, p.x - (i + 1) * S), Math.max(0, j * S - p.y, p.y - (j + 1) * S)); if (d < 240) for (let e = -2; e < 3; e++) if (d === 0 || Math.abs(e) < 2) o.push({ c: [i, j, k + e], d: d + Math.abs(e) * 60 }); }
    want3(o.sort((x, y) => x.d - y.d).map(x => x.c)); run.seen = run.far;
  }
  function choose() {                            // what follows the piece the cart is on
    if (run.s.type === 'bend') { run.next = run.lines.get(run.s.to); return; }
    const o = run.from.get(run.s.id) || [], side = s => { const a = s.pts[0], b = s.pts[1], c = s.pts[s.pts.length - 1]; return (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x); };
    o.sort((a, b) => side(a) - side(b)); run.ways = o.length;
    run.next = o[run.want < 0 ? o.length - 1 : run.want > 0 ? 0 : Math.floor(Math.random() * o.length)];
  }
  const at = (s, q, t) => { const a = s.pts[q], b = s.pts[q + 1]; return new THREE.Vector3(a.x + (b.x - a.x) * t, a.z + (b.z - a.z) * t, -(a.y + (b.y - a.y) * t)); };
  const ahead = m => { let s = run.s, q = run.q, t = run.t, hop = false; for (;;) { const l = V(s.pts[q]).distanceTo(V(s.pts[q + 1])), left = l * (1 - t); if (left > m) return at(s, q, t + m / l); m -= left; t = 0; if (++q >= s.pts.length - 1) { if (hop || !run.next) return V(s.pts[s.pts.length - 1]); s = run.next; q = 0; hop = true; } } };
  let last = 0; const look = new THREE.Vector3();
  function ride(dt) {
    let m = run.v * dt; run.far += m;
    for (let guard = 0; guard < 200; guard++) {
      const a = V(run.s.pts[run.q]), b = V(run.s.pts[run.q + 1]), l = a.distanceTo(b), left = l * (1 - run.t); run.slope = (a.y - b.y) / l;
      if (left > m) { run.t += m / l; break; }
      m -= left; run.t = 0;
      if (++run.q >= run.s.pts.length - 1) {
        if (!run.next) return stop();
        if (run.s.type === 'line') { run.want = 0; press($('left'), false); press($('right'), false); }
        run.s = run.next; run.q = 0;
        const c = run.s.type === 'line' ? run.s.cube : null; if (c && c.join() !== run.c.join()) { run.c = c; near(); dress(); }
        choose();
      }
    }
    run.v = Math.max(7, Math.min(32, run.v + (9.81 * run.slope / Math.hypot(1, run.slope) - 0.0017 * run.v * run.v) * dt));
    const p = at(run.s, run.q, run.t), f = ahead(9); cam.position.set(p.x, p.y + 1.7, p.z); f.y += 1.2; if (look.distanceTo(f) > 30) look.copy(f); look.lerp(f, Math.min(1, dt * 9)); cam.lookAt(look);
    lamp.position.copy(cam.position); if (run.far - run.seen > 60) around();
    $('read').textContent = `${Math.round(run.v)} m/s, ${Math.round(run.far)} m ridden` + (run.s.type === 'line' && run.ways > 1 ? ', switch ahead' : '');
  }
  const fit = () => { const a = canvas.clientWidth, b = canvas.clientHeight; if (!a || !b) return; R.setPixelRatio(Math.min(2, devicePixelRatio)); R.setSize(a, b, false); cam.aspect = a / b; cam.updateProjectionMatrix(); };
  new ResizeObserver(fit).observe(canvas); fit();
  new MutationObserver(paint).observe(document.documentElement, { attributes: true }); matchMedia('(prefers-color-scheme: dark)').addEventListener('change', paint);
  let seen = true; new IntersectionObserver(e => { seen = e[0].isIntersecting; }).observe(canvas);
  const loop = t => { requestAnimationFrame(loop); const dt = Math.min(0.05, (t - last) / 1000); last = t; if (!seen) return; if (run) ride(dt); R.render(scene, cam); };
  paint(); reset(); requestAnimationFrame(loop);
  const want = v => { if (!run) return; run.want = run.want === v ? 0 : v; press($('left'), run.want < 0); press($('right'), run.want > 0); if (run.s.type === 'line') choose(); };
  $('go').onclick = () => { if (run) return stop(); start(); canvas.scrollIntoView({ block: 'center' }); }; $('stop').onclick = stop; $('left').onclick = () => want(-1); $('right').onclick = () => want(1);
  addEventListener('keydown', e => { if (!run) return; if (e.key === 'ArrowLeft') { want(-1); e.preventDefault(); } if (e.key === 'ArrowRight') { want(1); e.preventDefault(); } if (e.key === 'Escape') stop(); });
  return { reset: k => run ? stop() : reset(k), dress, made, ready: () => todo.every(c => groups.has(c.join())), step: (s) => { for (let q = 0; q < s * 30; q++) if (run) ride(1 / 30); } };
}

const buttons = () => {
  $('steps').innerHTML = STEPS.map((s, q) => `<button id="s${q}" aria-pressed="${q === step}">${s[0]}</button>`).join('');
  STEPS.forEach((s, q) => $('s' + q).onclick = () => { step = q; buttons(); flat(); });
  const name = k => ['Lowest', 'Third', 'Second', 'Top'][k], dot = k => `<span class="sw" style="display:inline-block;vertical-align:-1px;background:${COL[k]}"></span> ${name(k)}`;
  $('lay').innerHTML = LAY.map(k => `<button id="f${k}" aria-pressed="${k === layer}">${dot(k)}</button>`).join(''); LAY.forEach(k => $('f' + k).onclick = () => { layer = k; buttons(); flat(); });
  $('show').innerHTML = LAY.map(k => `<button id="v${k}" aria-pressed="${shown.has(k)}">${dot(k)}</button>`).join(''); LAY.forEach(k => $('v' + k).onclick = () => { shown.has(k) ? shown.delete(k) : shown.add(k); buttons(); if (T) T.dress(); });
};
const take = keep => { w = World(Math.abs(parseInt($('seed').value, 10) || 0)); rk = Rock(w); flat(); if (T) T.reset(keep); };
$('new').onclick = () => { $('seed').value = Math.floor(Math.random() * 99999); take(true); };
$('seed').onchange = () => take(true); $('size').onchange = () => { n = +$('size').value; take(false); };
$('rock').onclick = () => { rock = !rock; press($('rock'), rock); if (T) T.dress(); }; $('cut').oninput = () => { if (T) T.dress(); };
buttons(); take();
try { T = deep(); } catch (e) { console.log(e); const p = document.createElement('p'); p.textContent = '3D could not start here: ' + e.message; p.style.padding = '16px'; $('deep').replaceWith(p); }
window.sketch = { T: () => T, step: q => { step = q; buttons(); flat(); } };
}
