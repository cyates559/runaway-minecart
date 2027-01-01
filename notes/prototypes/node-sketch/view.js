// The page: the flat drawing (SVG), the 3D view (three.js) and the ride. All track comes from gen.js.
{
const { World, S, GAP } = NodeSketch, $ = id => document.getElementById(id);
const COL = ['#1f78d1', '#e08a00', '#0c9a7b', '#8a4fd0'], LAY = [3, 2, 1, 0], HOT = '#e0203c';
let w, n = 2, layer = 3, step = 3, shown = new Set(LAY), rock = false, posts = true;
const STEPS = [
  ['Points', 'Squares are doors on the faces, shared by both cubes. A black disc is a drop: arrow down, the lines go to the layer below; arrow up, they come from the one above. Every other point sits loosely in its own patch of ground, so none are too close.'],
  ['Joined up', 'The points are joined into triangles. Lines drawn like this never cross each other, so tracks can only meet at a point.'],
  ['Heights', 'Lighter is higher. Each height is worked out from its neighbours, all at once, so every point has a lower neighbour to run down to and a higher one to come from.'],
  ['Lines', 'One line for every door, downhill the whole way. Where lines meet, the seed decides: a switch, a level crossing, or one over the other. Two lines on one edge may run side by side.'],
  ['Bends', 'Every bend stays inside the circle of its own point, and the circles in a cube never touch. Red is a bend tighter than 18 m.']];
const cubes = () => { const o = []; for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) o.push([i, j]); return o; };
const press = (b, on) => b.setAttribute('aria-pressed', on);

function flat() {
  const Y = y => (n * S - y).toFixed(1), X = x => x.toFixed(1), o = [], col = COL[layer];
  const ln = (a, b, c, wd) => `<line x1="${X(a.x)}" y1="${Y(a.y)}" x2="${X(b.x)}" y2="${Y(b.y)}" stroke="${c}" stroke-width="${wd}" stroke-linecap="round" stroke-linejoin="round"/>`;
  const poly = (p, c, wd) => `<polyline points="${p.map(q => X(q.x) + ',' + Y(q.y)).join(' ')}" fill="none" stroke="${c}" stroke-width="${wd}" stroke-linecap="round" stroke-linejoin="round"/>`;
  const count = {}, add = k => count[k] = (count[k] || 0) + 1; let red = 0, all = 0, dbl = 0;
  for (const [i, j] of cubes()) {
    const L = w.lines(i, j, layer), P = L.P;
    if (step === 2) for (const t of L.tris) { const h = (t.reduce((s, a) => s + P[a].z, 0) / 3 - GAP * layer) / (GAP / 2); const g = Math.round(150 + 90 * h); o.push(`<polygon points="${t.map(a => X(P[a].x) + ',' + Y(P[a].y)).join(' ')}" fill="rgb(${g},${g},${g})"/>`); }
    if (step === 1 || step === 2) { const seen = new Set(); L.adj.forEach((v, a) => v.forEach(b => { if (!seen.has(b + '>' + a)) { seen.add(a + '>' + b); o.push(ln(P[a], P[b], step === 2 ? '#555' : 'var(--soft)', 1.5)); } })); }
    if (step === 3) { const seen = new Set(); L.adj.forEach((v, a) => v.forEach(b => { if (!seen.has(b + '>' + a)) { seen.add(a + '>' + b); o.push(ln(P[a], P[b], 'var(--line)', 0.8)); } })); }
    if (step === 3) for (const e of L.E.values()) {
      for (const l of e.lanes) { const ox = -e.u.y * l * 3.5, oy = e.u.x * l * 3.5; o.push(ln({ x: e.A.x + ox, y: e.A.y + oy }, { x: e.B.x + ox, y: e.B.y + oy }, col, 4)); }
      const x = (e.A.x + e.B.x) / 2, y = (e.A.y + e.B.y) / 2; o.push(`<path d="M-7,-6L7,0L-7,6Z" fill="var(--ink)" transform="translate(${X(x)},${Y(y)}) rotate(${-Math.atan2(e.u.y, e.u.x) * 57.296})"/>`);
    }
    if (step === 4) P.slice(0, L.graphN).forEach((p, a) => { if (L.nodes.has(a) || a === 0) o.push(`<circle cx="${X(p.x)}" cy="${Y(p.y)}" r="${p.T.toFixed(1)}" fill="none" stroke="var(--line)"/>`); });
    for (const e of L.E.values()) if (e.lanes.length > 1) dbl++;
    for (const nd of L.nodes.values()) add(nd.type);
  }
  const bends = [];
  for (const [i, j] of cubes()) for (const s of w.track(i, j, layer)) {
    if (s.type === 'bend') { all++; if (s.r < 18) red++; }
    if (step === 4) s.type === 'bend' ? bends.push(poly(s.pts, s.r < 18 ? HOT : col, 4)) : s.gap ? (o.push(poly(s.pts.slice(0, s.gap[0] + 1), col, 4)), o.push(poly(s.pts.slice(s.gap[1]), col, 4))) : o.push(poly(s.pts, col, 4));
  }
  o.push(...bends);
  for (const [i, j] of cubes()) {
    const L = w.lines(i, j, layer);
    L.P.slice(0, L.graphN).forEach((p, a) => {
      const x = X(p.x), y = Y(p.y), nd = L.nodes.get(a);
      if (p.kind === 'door') o.push(`<rect x="${p.x - 7}" y="${n * S - p.y - 7}" width="14" height="14" fill="var(--bg)" stroke="var(--ink)" stroke-width="3"/>`);
      else if (a === 0) o.push(`<circle cx="${x}" cy="${y}" r="15" fill="var(--ink)"/><path d="${L.dr ? 'M-7,-5H7L0,8Z' : 'M-7,5H7L0,-8Z'}" fill="var(--bg)" transform="translate(${x},${y})"/>`);
      else if (step < 3) o.push(`<circle cx="${x}" cy="${y}" r="5" fill="var(--ink)"/>`);
      if (step >= 3 && nd && (nd.type === 'level crossing' || nd.type === 'bridge')) o.push(`<text x="${x}" y="${+y - 24}" text-anchor="middle" stroke="var(--rock)" stroke-width="5" paint-order="stroke" font-size="17">${nd.type === 'bridge' ? 'over and under' : 'level crossing'}</text>`);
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
  scene.add(new THREE.HemisphereLight(0xffffff, 0x6a7275, 0.85)); const sun = new THREE.DirectionalLight(0xffffff, 0.6); sun.position.set(1, 2, 0.6); scene.add(sun);
  const mat = c => new THREE.MeshLambertMaterial({ color: c, side: THREE.DoubleSide });
  const M = { lay: COL.map(mat), hot: mat(HOT), rail: mat('#8d979a'), tie: mat('#6f5238'), rock: new THREE.MeshLambertMaterial({ color: '#8b9492', side: THREE.DoubleSide, flatShading: true }), box: new THREE.LineBasicMaterial({ color: '#7c878a' }) };
  const cube = new THREE.BoxGeometry(1, 1, 1);
  const pal = k => ((k % 4) + 4) % 4;
  function build(i, j, k) {
    const g = new THREE.Group(), ribbons = { lay: [], hot: [], rail: [] }, ties = [], legs = [];
    const strip = (to, p, a, b, h) => { for (let q = 0; q + 1 < p.length; q++) { const c = (s, o) => to.push(s.x + s.nx * o, s.z + h, -(s.y + s.ny * o)); const A = p[q], B = p[q + 1]; c(A, a); c(A, b); c(B, a); c(B, a); c(A, b); c(B, b); } };
    for (const s of w.track(i, j, k)) {
      const pts = s.pts.map((p, q) => { const a = s.pts[Math.max(0, q - 1)], b = s.pts[Math.min(s.pts.length - 1, q + 1)], l = Math.hypot(b.x - a.x, b.y - a.y) || 1; return { ...p, nx: -(b.y - a.y) / l, ny: (b.x - a.x) / l }; });
      for (const part of s.gap ? [pts.slice(0, s.gap[0] + 1), pts.slice(s.gap[1])] : [pts]) {
        strip(s.r < 18 ? ribbons.hot : ribbons.lay, part, -1.1, 1.1, -0.25); strip(ribbons.rail, part, 0.4, 0.5, 0); strip(ribbons.rail, part, -0.5, -0.4, 0);
        let due = 0, leg = 4;
        for (let q = 0; q + 1 < part.length; q++) {
          const A = part[q], B = part[q + 1], l = Math.hypot(B.x - A.x, B.y - A.y), at = Math.atan2(B.y - A.y, B.x - A.x);
          for (; due < l; due += 1.5) { const t = due / l; ties.push([A.x + (B.x - A.x) * t, A.y + (B.y - A.y) * t, A.z + (B.z - A.z) * t - 0.12, at]); } due -= l;
          for (; leg < l; leg += 8) { const t = leg / l, x = A.x + (B.x - A.x) * t, y = A.y + (B.y - A.y) * t, z = A.z + (B.z - A.z) * t - 0.3; if (x < i * S || x >= (i + 1) * S || y < j * S || y >= (j + 1) * S) continue; const f = w.floorAt(i, j, k, x, y); if (f !== null && z - f > 0.8) for (const o of [-0.9, 0.9]) legs.push([x + A.nx * o, y + A.ny * o, z, z - f]); } leg -= l;
        }
      }
    }
    const mesh = (v, m) => { if (!v.length) return; const b = new THREE.BufferGeometry(); b.setAttribute('position', new THREE.Float32BufferAttribute(v, 3)); b.computeVertexNormals(); const o = new THREE.Mesh(b, m); g.add(o); return o; };
    mesh(ribbons.lay, M.lay[pal(k)]); mesh(ribbons.hot, M.hot); mesh(ribbons.rail, M.rail);
    const mx = new THREE.Matrix4(), qt = new THREE.Quaternion(), up = new THREE.Vector3(0, 1, 0);
    const many = (list, f) => { const o = new THREE.InstancedMesh(cube, M.tie, list.length); list.forEach((t, q) => { f(t); o.setMatrixAt(q, mx); }); o.frustumCulled = false; g.add(o); return o; };
    g.ties = many(ties, t => mx.compose(new THREE.Vector3(t[0], t[2], -t[1]), qt.setFromAxisAngle(up, t[3]), new THREE.Vector3(0.28, 0.14, 1.8)));
    g.legs = many(legs, t => mx.compose(new THREE.Vector3(t[0], t[2] - t[3] / 2, -t[1]), qt.identity(), new THREE.Vector3(0.3, t[3], 0.3)));
    const f = w.floor(i, j, k), v = []; for (const t of f.tris) for (const a of t) v.push(f.pl.P[a].x, f.under[a], -f.pl.P[a].y);
    g.rock = mesh(v, M.rock);
    const e = new THREE.LineSegments(new THREE.EdgesGeometry(new THREE.BoxGeometry(S, GAP, S)), M.box); e.position.set((i + 0.5) * S, k * GAP, -(j + 0.5) * S); g.add(e); g.frame = e;
    return g;
  }
  const drop = (key, g) => { scene.remove(g); g.traverse(o => { if (o.geometry && o.geometry !== cube) o.geometry.dispose(); if (o.isInstancedMesh) o.dispose(); }); groups.delete(key); };
  const need = (i, j, k) => { const key = `${i},${j},${k}`; if (!groups.has(key)) { const g = build(i, j, k); groups.set(key, g); scene.add(g); return true; } return false; };
  const dress = () => groups.forEach((g, key) => { const k = +key.split(',')[2]; g.visible = !!run || shown.has(k); g.rock.visible = !!run || rock; g.legs.visible = posts; g.frame.visible = !run; });
  let run = null;
  function paint() {
    const night = getComputedStyle(document.body).backgroundColor, rgb = night.match(/[\d.]+/g).map(Number), dark = rgb[0] < 100;
    scene.background = new THREE.Color(run ? '#1b2022' : dark ? '#23292b' : '#e3e6e5'); scene.fog = run ? new THREE.Fog('#1b2022', 40, 420) : null;
  }
  function reset(keep) { for (const [k, g] of [...groups]) drop(k, g); for (const [i, j] of cubes()) for (const k of LAY) need(i, j, k); dress(); if (!keep) home(); }
  function home() { const c = n * S / 2; orbit.target.set(c, GAP * 1.2, -c); cam.position.set(c + n * S * 0.3, GAP * 1.5 + n * S * 0.5, -c + n * S * 0.62); orbit.update(); }
  // The ride: along one piece after another, making cubes as it reaches them.
  function start() {
    let c = null; for (const k of LAY) for (const [i, j] of cubes()) if (!c && !w.drains(i, j, k)) c = [i, j, k];
    const s = w.track(...c).find(q => q.type === 'line' && q.e.a === 0);
    run = { s, q: 0, t: 0, c, v: 14, far: 0, lines: new Map(), from: new Map(), got: new Set(), next: null, want: 0, was: 0 }; near(); choose(); orbit.enabled = false; $('ride').style.display = 'flex'; paint(); dress();
  }
  function stop() { run = null; orbit.enabled = true; $('ride').style.display = 'none'; paint(); reset(); }
  function near() {
    const [i, j, k] = run.c;
    for (const d of [[0, 0, 0], [1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, -1]]) { const a = [i + d[0], j + d[1], k + d[2]], key = a.join(); if (run.got.has(key)) continue; run.got.add(key); for (const s of w.track(...a)) { s.cube = a; if (s.type === 'line') run.lines.set(s.id, s); else { if (!run.from.has(s.from)) run.from.set(s.from, []); run.from.get(s.from).push(s); } } }
    run.todo = []; for (const e of [0, -1, 1, -2]) for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) if (Math.abs(a) + Math.abs(b) < (e === 0 || e === -1 ? 3 : 1)) run.todo.push([i + a, j + b, k + e]);
    const keep = new Set(run.todo.map(String)); for (const [key, g] of [...groups]) if (!keep.has(key)) drop(key, g);
    run.todo.sort((x, y) => Math.abs(x[0] - i) + Math.abs(x[1] - j) - Math.abs(y[0] - i) - Math.abs(y[1] - j)); need(i, j, k);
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
    run.v += (16 + 14 * Math.max(0, run.slope) - run.v) * Math.min(1, dt);
    const p = at(run.s, run.q, run.t), f = ahead(9); cam.position.set(p.x, p.y + 1.7, p.z); f.y += 1.2; if (look.distanceTo(f) > 30) look.copy(f); look.lerp(f, Math.min(1, dt * 9)); cam.lookAt(look);
    const g = run.todo.find(c => !groups.has(c.join())); if (g) { need(...g); dress(); }
    $('read').textContent = `${Math.round(run.v)} m/s, ${Math.round(run.far)} m ridden` + (run.s.type === 'line' && run.ways > 1 ? ', switch ahead' : '');
  }
  const fit = () => { const a = canvas.clientWidth, b = canvas.clientHeight; if (!a || !b) return; R.setPixelRatio(Math.min(2, devicePixelRatio)); R.setSize(a, b, false); cam.aspect = a / b; cam.updateProjectionMatrix(); };
  new ResizeObserver(fit).observe(canvas); fit();
  new MutationObserver(paint).observe(document.documentElement, { attributes: true }); matchMedia('(prefers-color-scheme: dark)').addEventListener('change', paint);
  let seen = true; new IntersectionObserver(e => { seen = e[0].isIntersecting; }).observe(canvas);
  const loop = t => { requestAnimationFrame(loop); const dt = Math.min(0.05, (t - last) / 1000); last = t; if (!seen) return; if (run) ride(dt); R.render(scene, cam); };
  paint(); reset(); requestAnimationFrame(loop);
  const want = v => { if (!run) return; run.want = run.want === v ? 0 : v; press($('left'), run.want < 0); press($('right'), run.want > 0); if (run.s.type === 'line') choose(); };
  $('go').onclick = () => run ? stop() : start(); $('stop').onclick = stop; $('left').onclick = () => want(-1); $('right').onclick = () => want(1);
  addEventListener('keydown', e => { if (!run) return; if (e.key === 'ArrowLeft') { want(-1); e.preventDefault(); } if (e.key === 'ArrowRight') { want(1); e.preventDefault(); } if (e.key === 'Escape') stop(); });
  return { reset: k => run ? stop() : reset(k), dress, step: (s) => { for (let q = 0; q < s * 30; q++) if (run) ride(1 / 30); } };
}

const buttons = () => {
  $('steps').innerHTML = STEPS.map((s, q) => `<button id="s${q}" aria-pressed="${q === step}">${s[0]}</button>`).join('');
  STEPS.forEach((s, q) => $('s' + q).onclick = () => { step = q; buttons(); flat(); });
  const name = k => ['Lowest', 'Third', 'Second', 'Top'][k], dot = k => `<span class="sw" style="display:inline-block;vertical-align:-1px;background:${COL[k]}"></span> ${name(k)}`;
  $('lay').innerHTML = LAY.map(k => `<button id="f${k}" aria-pressed="${k === layer}">${dot(k)}</button>`).join(''); LAY.forEach(k => $('f' + k).onclick = () => { layer = k; buttons(); flat(); });
  $('show').innerHTML = LAY.map(k => `<button id="v${k}" aria-pressed="${shown.has(k)}">${dot(k)}</button>`).join(''); LAY.forEach(k => $('v' + k).onclick = () => { shown.has(k) ? shown.delete(k) : shown.add(k); buttons(); if (T) T.dress(); });
};
const take = keep => { w = World(Math.abs(parseInt($('seed').value, 10) || 0)); flat(); if (T) T.reset(keep); };
$('new').onclick = () => { $('seed').value = Math.floor(Math.random() * 99999); take(true); };
$('seed').onchange = () => take(true); $('size').onchange = () => { n = +$('size').value; take(false); };
$('rock').onclick = () => { rock = !rock; press($('rock'), rock); if (T) T.dress(); }; $('post').onclick = () => { posts = !posts; press($('post'), posts); if (T) T.dress(); };
buttons(); take();
try { T = deep(); } catch (e) { console.log(e); const p = document.createElement('p'); p.textContent = '3D could not start here: ' + e.message; p.style.padding = '16px'; $('deep').replaceWith(p); }
window.sketch = { T: () => T, step: q => { step = q; buttons(); flat(); } };
}
