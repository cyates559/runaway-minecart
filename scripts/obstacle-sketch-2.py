# The second sheet of obstacle sketches (round `obstacle-sketches`,
# notes/rounds/obstacle-sketches.md): the cart full of TNT, drawn from the user's words. Nothing
# here is in the game. The tools, the sizes and the painter are the first sheet's
# (obstacle-sketch.py); this file adds the things and a second light.
#   python scripts/obstacle-sketch-2.py [out-folder] [only-this-figure ...]
# The page is screenshots/obstacle-sketches/index.html (not in git). No packages needed.
#
# Seat pictures are cut out of a 1920 x 1080 screen pixel for pixel and then enlarged, so they
# show no more than a screen would. Each comes in two lights: the page's workshop light, and
# `mine_light`, an estimate of the game's own from its settings (lighting.rs, track.rs).
import importlib.util, math, os, sys
from multiprocessing import Pool

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location('sketch1', os.path.join(HERE, 'obstacle-sketch.py'))
D = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(D)

DECIDE = 40.0        # yard/lanes.rs STOPS_AT: from the place to change over to what closes the lane
EARLY = 76.0         # 3.0 s and the 0.8 s of a dodge at 20 m/s: "seen in time" near the top
STOP_BEFORE = 5.0    # a buffer stop stands this far before what it warns of (round `obstacles`)

# TNT, as far as a sketch must choose something: red paper, paler ends, a short fuse.
TNT = (0.78, 0.16, 0.11)
TNT_PLAIN = (0.74, 0.60, 0.42)
FUSE = (0.80, 0.76, 0.66)
BAND = (0.20, 0.18, 0.17)

# The game's colours where the first sheet draws them brighter than they are.
GAME_COLOURS = dict(DIRT=(0.42, 0.35, 0.27), GRAVEL=(0.36, 0.38, 0.43), TIMBERC=(0.36, 0.26, 0.16),
                    STEEL=(0.26, 0.26, 0.28), RAIL=(0.42, 0.42, 0.43))
PAGE_COLOURS = {k: getattr(D, k) for k in GAME_COLOURS}

def palette(colours):
    for k, v in colours.items():
        setattr(D, k, v)
    D.floor.__defaults__ = (colours['DIRT'],)

# ---------------------------------------------------------------- the TNT
def stick(c, along, r, half, key, color=TNT, fuse=True, gid=None, sides=8):
    """One stick: its middle, the way it points, its radius and half its length."""
    d = D.norm(along)
    u = D.norm(D.cross((0.0, 1.0, 0.0), d)) if abs(d[1]) < 0.95 else (1.0, 0.0, 0.0)
    v = D.cross(d, u)
    ring = D.ngon(0.0, 0.0, r, sides, math.pi / sides)
    a = [D.add(D.add(D.add(c, D.mul(d, -half)), D.mul(u, x)), D.mul(v, y)) for x, y in ring]
    b = [D.add(p, D.mul(d, 2 * half)) for p in a]
    col = D.tint(color, 1.0 + 0.10 * D.jit('tnt', key))
    gid = gid or ('stick', key)
    out = [D.Solid([[a[i], a[(i + 1) % sides], b[(i + 1) % sides], b[i]] for i in range(sides)], col, gid),
           D.Solid([a, b], D.tint(color, 1.28), gid)]
    if fuse:
        tip = D.add(c, D.mul(d, half))
        bent = D.add(D.add(tip, D.mul(d, 0.07)), (0.03 * D.jit('fx', key), 0.03, 0.03 * D.jit('fz', key)))
        out.append(D.bar(tip, bent, 0.009, 0.009, FUSE, gid))
    return out

def bundle(c, along, r, half, key, color=TNT):
    """Seven sticks tied with one dark band."""
    d = D.norm(along)
    u = D.norm(D.cross((0.0, 1.0, 0.0), d)) if abs(d[1]) < 0.95 else (1.0, 0.0, 0.0)
    v = D.cross(d, u)
    out = []
    for k in range(7):
        x, y = (0.0, 0.0) if k == 0 else (2 * r * math.cos(k * math.pi / 3), 2 * r * math.sin(k * math.pi / 3))
        out += stick(D.add(D.add(c, D.mul(u, x)), D.mul(v, y)), d, r, half, (key, k), color, fuse=(k == 0), gid=('b', key, k), sides=6)
    ring = D.ngon(0.0, 0.0, 3.12 * r, 6, 0.0)
    a = [D.add(D.add(D.add(c, D.mul(d, -0.035)), D.mul(u, x)), D.mul(v, y)) for x, y in ring]
    b = [D.add(p, D.mul(d, 0.07)) for p in a]
    out.append(D.Solid([[a[i], a[(i + 1) % 6], b[(i + 1) % 6], b[i]] for i in range(6)], BAND, ('band', key)))
    return out

# The tub inside its rim: half across and half along at the height of the brim.
IN_X, IN_Z, BRIM = 0.43, 0.65, 1.01

def standing(color=TNT):
    """On end, side by side like pencils in a cup, a hand over the brim."""
    out, r, row = [], 0.062, 0
    z = -IN_Z + r + 0.01
    while z < IN_Z - r:
        x = -IN_X + r + 0.01 + (r if row % 2 else 0.0)
        while x < IN_X - r + 0.005:
            top = BRIM + 0.10 + 0.05 * D.jit('stand', row, round(x, 2))
            out += stick((x, top - 0.16, z), (0.04 * D.jit('sx', row, x), 1.0, 0.04 * D.jit('sz', row, x)), r, 0.16, ('s', row, round(x, 2)), color)
            x += 2 * r + 0.004
        z += r * math.sqrt(3) + 0.006
        row += 1
    return out

def lying(layers=4, color=TNT):
    """Lying across the cart, stacked like firewood, each layer one stick shorter."""
    out, r = [], 0.075
    n0, step = 8, 2 * r + 0.006
    for k in range(-1, layers - 1):
        n = n0 - max(0, k)
        half = 0.39 if k < 1 else 0.36
        for i in range(n):
            z = (i - (n - 1) / 2) * step
            y = BRIM - 0.03 + k * r * 1.76
            flip = 1.0 if D.jit('flip', k, i) > 0 else -1.0
            out += stick((0.025 * D.jit('lx', k, i), y, z), (flip, 0.0, 0.03 * D.jit('ly', k, i)), r, half, ('l', k, i), color, fuse=k > 0)
    return out

LAYERS = {'level': 1, 'heap': 3, 'over': 4}

def thrown(full='heap', color=TNT, size=1.0):
    """Bundles thrown in any way: 'level' to the brim, 'heap' over it, 'over' and spilling.
    The lowest layer fills the opening from wall to wall; each one on it is smaller. A larger
    tub gets more bundles of the same size, not larger ones."""
    out, thick, half = [], 0.135, 0.21      # a bundle is three sticks across
    for lay in range(LAYERS[full]):
        hx, hz = IN_X * size - thick - 0.13 * max(0, lay - 1), IN_Z * size - half - 0.16 * max(0, lay - 1)
        if lay == 0:             # clear of the tub's sloping sides
            hx, hz = hx - 0.05, hz - 0.06
        nx, nz = max(1, round(2 * hx / 0.28) + 1), max(1, round(2 * hz / 0.40) + 1)
        for i in range(nx):
            for k in range(nz):
                key = (full if lay > 2 else 'pile', size, lay, i, k)
                x = (2 * i / (nx - 1) - 1) * hx if nx > 1 else 0.0
                z = (2 * k / (nz - 1) - 1) * hz if nz > 1 else 0.0
                head = math.radians((9 if lay == 0 else 80) * D.jit('head', key) + (0 if lay == 0 else 45))
                steep = math.radians((5 if lay == 0 else 17) * D.jit('steep', key))
                if lay:
                    x, z = x + 0.04 * D.jit('px', key), z + 0.05 * D.jit('pz', key)
                y = BRIM * size - 0.075 + 0.17 * lay - (0.07 if lay > 2 else 0.0) + 0.03 * D.jit('py', key)
                along = (math.sin(head) * math.cos(steep), math.sin(steep), math.cos(head) * math.cos(steep))
                out += bundle((x, y, z), along, 0.045, half, key, color)
    return out

def spilled(z=0.0, color=TNT):
    """What fell off the heap: two bundles and a few sticks on the ties and the bed."""
    out = []
    for n, (x, y, dz, head) in enumerate([(-0.02, 0.02, -1.15, 70), (-0.86, -0.06, -0.35, 20)]):
        h = math.radians(head)
        out += bundle((x, y, z + dz), (math.sin(h), 0.0, math.cos(h)), 0.045, 0.21, ('sp', n), color)
    for n, (x, y, dz, head) in enumerate([(-0.75, -0.13, -1.0, 40), (0.18, -0.07, -1.6, 110), (-0.8, -0.13, 0.45, 155), (0.8, -0.13, -0.7, 15)]):
        h = math.radians(head)
        out += stick((x, y, z + dz), (math.sin(h), 0.0, math.cos(h)), 0.05, 0.21, ('spl', n), color)
    return out

# ---------------------------------------------------------------- the cart it stands in
def empty_cart(size=1.0):
    """The game's own cart without its headlight. `size` over 1 makes the tub larger; the
    wheels stay on the same two rails and stay under it."""
    s = D.cart(gid='tntcart')[:-2]
    if size == 1.0:
        return s
    out = []
    for i, part in enumerate(s):
        if i < 4:            # wheels: a little larger, further apart along the track
            out.append(part.moved(lambda p: (p[0], p[1] * 1.2, p[2] * 1.2 + math.copysign(0.385 * (size - 1.2), p[2]) if abs(p[2]) > 0.19 else p[2] * 1.2)))
        elif i < 8:          # axles and beams
            out.append(part.moved(lambda p: (p[0], p[1] * size, p[2] * size)))
        else:
            out.append(part.moved(lambda p: D.mul(p, size)))
    return out

def big_wheels(size):
    """Wheels for the larger cart, drawn anew: stretching the small ones bends them."""
    out = []
    for sx in (-1, 1):
        for sz in (-1, 1):
            ring = D.ngon(sz * 0.385 * size, 0.24, 0.24, 12, math.pi / 12)
            out.append(D.prism(ring, 'x', sx * D.GAUGE_HALF - 0.05, sx * D.GAUGE_HALF + 0.05, D.CART_STEEL, 'tntcart'))
    return out

def tnt_cart(load, x=0.0, z=0.0, size=1.0, off=False):
    """The cart with its load, standing at (x, z). `off`: it has come off the rails, askew and
    leaning, its wheels down in the bed."""
    body = (empty_cart(size) if size == 1.0 else big_wheels(size) + empty_cart(size)[4:])
    body += load
    if off:
        cy, sy = math.cos(math.radians(24)), math.sin(math.radians(24))
        cr, sr = math.cos(math.radians(9)), math.sin(math.radians(9))
        cp, sp = math.cos(math.radians(5)), math.sin(math.radians(5))
        def pose(p):
            a = (p[0] * cr + p[1] * sr, -p[0] * sr + p[1] * cr, p[2])     # leans to the right
            b = (a[0], a[1] * cp + a[2] * sp, -a[1] * sp + a[2] * cp)     # its near end down
            return (b[0] * cy + b[2] * sy, b[1], -b[0] * sy + b[2] * cy)
        body = [s.moved(pose) for s in body]
        low = min(p[1] for s in body for f in s.faces for p in f)
        drop = -0.24 - low
        body = [s.moved(lambda p: (p[0] + 0.12, p[1] + drop, p[2])) for s in body]
    return [s.moved(lambda p: (p[0] + x, p[1], p[2] + z)) for s in body]

# ---------------------------------------------------------------- the mine's own light, estimated
def lin(c): return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c)
def srgb(c): return tuple(max(0.0, min(1.0, 12.92 * v if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055)) for v in c)

EXPOSURE = 1.0 / (1.2 * 2 ** 9.7)                    # Bevy's default camera
AMBIENT = tuple(420.0 * EXPOSURE * v for v in lin((0.85, 0.88, 1.0)))
MINE_FOG = lin((0.16, 0.16, 0.18))
FOG_DENSITY = math.sqrt(-math.log(0.05)) / 180.0     # from_visibility_squared(180 m)

def lamp(pos, lumens, reach, color, p, n):
    """What one of Bevy's point lights adds at p on a face looking along n."""
    d = D.sub(pos, p)
    r2 = max(0.01, D.dot(d, d))
    if r2 > reach * reach:
        return (0.0, 0.0, 0.0)
    cos = D.dot(d, n) / math.sqrt(r2)
    if cos <= 0:
        return (0.0, 0.0, 0.0)
    k = lumens / (4 * math.pi) / r2 * (1 - (r2 / reach ** 2) ** 2) ** 2 * cos / math.pi * EXPOSURE
    return D.mul(lin(color), k)

def mine_light(cart_z=0.0, lane_x=0.0, lanterns=()):
    """A shader: colour, middle and normal of a face, and the eye, to a colour on the screen."""
    lamps = [((4.3 if k % 2 else -4.3, 2.1, 14.0 * k + 5.0), 60000.0, 16.0, (1.0, 0.82, 0.55)) for k in range(-2, 9)]
    lamps += [(p, 40000.0, 9.0, (1.0, 0.1, 0.05)) for p in lanterns]
    head = (lane_x, 0.69, cart_z + 0.85)
    aim = D.norm((0.0, -0.08, 1.0))
    co, ci = math.cos(0.6), math.cos(0.35)
    def shade(solid, cen, nrm, eye):
        if solid.gid == 'lantern':
            return (1.0, 0.30, 0.20)
        light = AMBIENT
        for l in lamps:
            if abs(l[0][2] - cen[2]) < l[2]:
                light = D.add(light, lamp(*l, cen, nrm))
        to = D.norm(D.sub(cen, head))
        c = D.dot(to, aim)
        if c > co:
            t = min(1.0, (c - co) / (ci - co))
            light = D.add(light, D.mul(lamp(head, 3.0e6, 120.0, (1.0, 0.92, 0.75), cen, nrm), t * t))
        a = lin(solid.color)
        col = tuple(a[i] * light[i] for i in range(3))
        d = D.sub(cen, eye)
        keep = math.exp(-D.dot(d, d) * FOG_DENSITY ** 2)
        col = tuple(MINE_FOG[i] + (col[i] - MINE_FOG[i]) * keep for i in range(3))
        return srgb(tuple(v / (1.0 + v) for v in col))
    return shade

class Cut(D.Persp):
    """A piece of the 1920 x 1080 screen, `w` x `h` pixels about where point `at` is seen,
    each pixel made of `ss` x `ss` finer ones."""
    def __init__(self, at, w=240, h=135, ss=3, cart_z=0.0, lane_x=0.0):
        self.full = D.seat_view(cart_z, lane_x, 1920 * ss, 1080 * ss)
        self.eye, self.ss, self.w, self.h = self.full.eye, ss, w * ss, h * ss
        x, y = self.full.pt(at)
        self.ox, self.oy = x - self.w / 2, y - self.h / 2
    def view_dir(self, p): return self.full.view_dir(p)
    def dist(self, p): return self.full.dist(p)
    def poly(self, f):
        q = self.full.poly(f)
        return q and [(a - self.ox, b - self.oy, c) for a, b, c in q]

def paint_with(scene, view, shade, bg):
    cv = D.Canvas(view.w, view.h, D.pack(bg))
    for n, s in enumerate(scene):
        for f in s.faces:
            nrm = (0.0, 0.0, 0.0)
            for k in range(len(f)):
                p, r = f[k], f[(k + 1) % len(f)]
                nrm = D.add(nrm, ((p[1] - r[1]) * (p[2] + r[2]), (p[2] - r[2]) * (p[0] + r[0]), (p[0] - r[0]) * (p[1] + r[1])))
            nrm = D.norm(nrm)
            cen = D.mul((sum(p[0] for p in f), sum(p[1] for p in f), sum(p[2] for p in f)), 1.0 / len(f))
            if D.dot(nrm, view.view_dir(cen)) < 0:
                nrm = D.mul(nrm, -1.0)
            pts = view.poly(f)
            if pts:
                cv.fill(pts, D.pack(shade(s, cen, nrm, view.eye)), n + 1)
    return cv

def workshop(solid, cen, nrm, eye):
    """The first sheet's light and fog, without its dark outlines (a far thing drowns in them)."""
    lum = D.AMBIENT + (1.0 - D.AMBIENT) * max(0.0, D.dot(nrm, D.LIGHT))
    c = solid.color if solid.gid == 'lantern' else D.tint(solid.color, lum * 1.25)
    d = D.sub(cen, eye)
    t = 1.0 - math.exp(-math.sqrt(D.dot(d, d)) / 75.0)
    return tuple(c[i] + (D.FOG[i] - c[i]) * t for i in range(3))

def shrink(cv, ss, grow):
    """Average each ss x ss block to one screen pixel, then draw that pixel grow x grow."""
    w, h = cv.w // ss, cv.h // ss
    small = []
    for y in range(h):
        for x in range(w):
            r = g = b = 0
            for j in range(ss):
                at = (y * ss + j) * cv.w + x * ss
                for v in cv.c[at:at + ss]:
                    r += v >> 16
                    g += (v >> 8) & 255
                    b += v & 255
            n = ss * ss
            small.append((r // n << 16) | (g // n << 8) | b // n)
    out = D.Canvas(1, 1, 0)
    out.w, out.h = w * grow, h * grow
    out.c = []
    for y in range(h):
        line = [v for v in small[y * w:(y + 1) * w] for _ in range(grow)]
        out.c += line * grow
    return out

# ---------------------------------------------------------------- the pictures
LOADS = {'standing': standing, 'lying': lying, 'thrown': thrown}

def thing(kind, x=0.0, z=0.0):
    """What closes the track in one sketch: the solids to add, and keywords for that track()."""
    if kind == 'boulder':
        kw, extra, _ = D.boulder_track(D.SEED, 2.1, 1.6, 'snapped', x=x, zb=z)
        return extra, kw
    if kind == 'plain':
        return tnt_cart(thrown(color=TNT_PLAIN), x, z), {}
    if kind in LOADS:
        return tnt_cart(LOADS[kind](), x, z), {}
    if kind in ('level', 'heap'):
        return tnt_cart(thrown(kind), x, z), {}
    if kind == 'over':
        return tnt_cart(thrown('over'), x, z) + [s.moved(lambda p: (p[0] + x, p[1], p[2])) for s in spilled(z)], {}
    if kind == 'off':
        return tnt_cart(thrown('heap'), x, z, off=True), {}
    if kind == 'big':
        return tnt_cart(thrown(size=1.5), x, z, size=1.5), {}
    raise KeyError(kind)

def outline(kind):
    ext, _ = thing(kind)
    return D.hull([(p[0], p[1]) for s in ext for f in s.faces for p in f if p[1] > D.FLOOR])

def draw(job):
    """One picture, in a process of its own. Returns its name."""
    out, name, mode, arg = job
    if mode == 'near':
        palette(PAGE_COLOURS)
        ext, kw = thing(arg)
        v = D.Persp((-4.0, 2.5, -5.4), (0.0, 0.45, -1.35), 44.0, 960, 640)
        cv = D.paint(D.floor(-14, 14, -9, 16) + D.track(0, -9, 16, **kw) + ext + D.cart(z=-3.1), v)
    elif mode == 'line':
        palette(PAGE_COLOURS)
        v, scene, _ = line_up(arg)
        cv = D.paint(scene, v)
    else:
        kind, dist, light, stop = arg
        palette(GAME_COLOURS if light == 'mine' else PAGE_COLOURS)
        # `dist` is from the front of the player's cart to the first thing that stands there
        z = dist + D.CART_LENGTH / 2 + 0.72 + (STOP_BEFORE if stop else 0.0)
        ext, kw = thing(kind, 0.0, z)
        lanterns = []
        if stop:
            face = z - 0.72 - STOP_BEFORE
            ext = ext + D.buffer_stop(0.0, face)
            lanterns = [(0.0, 1.0, face - 0.25)]
        scene = D.lanes(-8, 130.0, own={1: kw}) + ext + D.cart()
        shade = mine_light(lanterns=lanterns) if light == 'mine' else workshop
        bg = (0.16, 0.16, 0.18) if light == 'mine' else D.FOG
        if mode == 'seat':
            v = Cut((0.0, 0.9, z))
            cv = shrink(paint_with(scene, v, shade, bg), v.ss, 4)
        else:                # the whole screen, half as large as the real one each way
            v = D.seat_view(w=1920, h=1080)
            cv = shrink(paint_with(scene, v, shade, bg), 2, 1)
    cv.png(os.path.join(out, name + '.png'))
    return name

def line_up(kinds):
    """The player's cart and the sketches one behind the other, from the side."""
    v = D.side_view(-1.6, 3.0 * len(kinds) + 1.5, -0.75, 2.35, ppm=100)
    scene = D.floor(-3, 3, -4, 16) + D.track(0, -4, 16) + D.cart(z=0.0)
    for n, kind in enumerate(kinds):
        scene += thing(kind, 0.0, 3.0 * (n + 1))[0]
    return v, scene, [0.0] + [3.0 * (n + 1) for n in range(len(kinds))]

def jobs():
    out = [(f'near-{k}', 'near', k) for k in ('standing', 'lying', 'thrown', 'level', 'over', 'off', 'big')]
    out += [('line-stack', 'line', ('standing', 'lying', 'thrown')), ('line-full', 'line', ('level', 'heap', 'over')), ('line-size', 'line', ('heap', 'big'))]
    for k in ('standing', 'lying', 'thrown', 'level', 'over', 'off', 'big', 'plain', 'boulder'):
        out.append((f'seat-{k}-mine', 'seat', (k, DECIDE, 'mine', False)))
    out.append(('seat-thrown-shop', 'seat', ('thrown', DECIDE, 'shop', False)))
    out.append(('seat-stop-mine', 'seat', ('thrown', DECIDE, 'mine', True)))
    for k in ('thrown', 'boulder'):
        out.append((f'early-{k}-mine', 'seat', (k, EARLY, 'mine', False)))
    out.append(('early-stop-mine', 'seat', ('thrown', EARLY, 'mine', True)))
    out += [('screen-mine', 'screen', ('thrown', DECIDE, 'mine', False))]
    return out

# ---------------------------------------------------------------- the page
def fig(name, words, wide=None):
    px = ' style="image-rendering:pixelated"' if name.startswith(('seat-', 'early-')) else ''
    st = f' style="flex-basis:{wide}px"' if wide else ''
    return f'<figure{st}><div class="pic"><img src="{name}.png" alt=""{px}></div><figcaption>{words}</figcaption></figure>'

def row(*figs): return '<div class="row">' + ''.join(figs) + '</div>'

def ask(n, question, answer):
    return f'<div class="ask"><b>Question {n}. {question}</b><br>I would say: {answer}</div>'

def body(room):
    def m(kind): return f'{room[kind][0]:.1f} m of room, {room[kind][1]:.1f} m when that cart leans toward it on two wheels'
    return ''.join([
        '<h1>The cart full of TNT: sketches to scale</h1>',
        '<ol><li>You asked for <i>"a minecart just filled to the brim with TNT"</i>, as one of the things that close a whole track.</li>',
        '<li>It is sketched here from close by, from the side, and from the rider\'s seat, always beside your own cart.</li>',
        '<li>Your words leave six things open, and the sketches differ there: how the TNT lies, how full the cart is, whether it still stands on its rails, how large it is, its colour, and whether something warns of it.</li>',
        '<li>What mattered most: from the seat you see only what stands over the brim. A heap shows; a cart that is only level full hardly does.</li>',
        '<li>Nothing here is in the game. The warning signs and what comes out of the wall are not drawn yet: they wait for your words.</li></ol>',
        '<h2>From the seat, first</h2><p>In the lanes you have to choose your track 40 m before the thing that closes it, about two seconds at 20 m/s. '
        'This is what the TNT cart looks like at that moment, standing on your own track.</p>',
        row(fig('screen-mine', '<b>The whole screen.</b> The TNT cart is the small red spot just over your own cart.')),
        row(fig('seat-thrown-mine', '<b>The middle of that screen, enlarged.</b> Each square is one dot of a 1920 by 1080 screen. The light is worked out from the game\'s lamp settings; it is my estimate, not a picture from the game.'),
            fig('seat-thrown-shop', '<b>The same in the bright light of this page,</b> so the shape is easier to read.')),
        '<p>All seat pictures below are the enlarged middle, 40 m before the cart, in the estimated light of the mine.</p>',
        '<h2>1. How does the TNT lie in the cart?</h2>',
        row(fig('near-standing', '<b>Standing on end,</b> side by side like pencils in a cup, fuses up.'),
            fig('near-lying', '<b>Lying across,</b> stacked like firewood.'),
            fig('near-thrown', '<b>Bundles of seven,</b> each tied with a dark band, thrown in any way.')),
        row(fig('line-stack', 'From the side: your cart, then the three in the same order.')),
        row(fig('seat-standing-mine', 'Standing: the pale fuses hide much of the red.'), fig('seat-lying-mine', 'Lying: a plain red block.'), fig('seat-thrown-mine', 'Bundles: a red heap.')),
        ask(1, 'Which way does it lie?', 'the bundles. Close by they look most like TNT, and from the seat they make a clear heap.'),
        '<h2>2. How full?</h2>',
        row(fig('near-level', '<b>Level with the brim.</b>'), fig('near-thrown', '<b>Heaped,</b> 0.4 m over the brim.'), fig('near-over', '<b>Overflowing,</b> 0.6 m over the brim, with some fallen on the track.')),
        row(fig('line-full', 'From the side: your cart, then level, heaped, overflowing.')),
        row(fig('seat-level-mine', 'Level: only a thin red line shows. It could pass for an ordinary cart.'), fig('seat-thrown-mine', 'Heaped.'), fig('seat-over-mine', 'Overflowing: the red on the track shows too.')),
        ask(2, 'How full is it?', 'heaped, and now and then overflowing, by the seed. Not level: one would see too late what it is.'),
        '<h2>3. On its rails, or off them?</h2>',
        row(fig('near-thrown', '<b>On the rails,</b> as if somebody parked it there.'), fig('near-off', '<b>Off the rails,</b> askew and leaning, its wheels down in the gravel.')),
        row(fig('seat-thrown-mine', 'On the rails.'), fig('seat-off-mine', 'Off the rails: a little wider, and crooked against the straight track.')),
        '<p class="soft">A cart lying on its side is not drawn: it would have poured out its TNT and no longer be full to the brim.</p>',
        ask(3, 'On the rails, off them, or both by the seed?', 'both by the seed, mostly on the rails.'),
        '<h2>4. How large, beside your cart?</h2>',
        row(fig('near-thrown', '<b>The same cart as yours.</b> A cart in the next lane has ' + m('thrown') + '.'),
            fig('near-big', '<b>Half as large again,</b> on the same rails, with more bundles of the same size. A cart in the next lane has ' + m('big') + '.')),
        row(fig('line-size', 'From the side: your cart, then the two sizes.')),
        row(fig('seat-thrown-mine', 'The same cart as yours.'), fig('seat-big-mine', 'Half as large again.')),
        ask(4, 'Which size?', 'the same as yours. It is then plainly a minecart like the one you sit in, and the heap already shows.'),
        '<h2>5. Its colour</h2><p>You did not name one. I drew the TNT red, because red already means "closed" in your mine.</p>',
        row(fig('seat-thrown-mine', 'Red.'), fig('seat-plain-mine', 'Plain paper colour, to compare: it looks like a cart full of wood.')),
        ask(5, 'Is red right?', 'yes.'),
        '<h2>6. With or without a warning before it</h2><p>You wanted boulders both ways: behind a buffer stop, and bare. Here are the same two for the TNT cart, and the bare boulder to compare.</p>',
        row(fig('seat-thrown-mine', 'Bare, 40 m before it.'), fig('seat-stop-mine', 'With a buffer stop 5 m in front of it, 40 m before the stop. The lantern is far brighter, but the stop hides much of the cart.'),
            fig('seat-boulder-mine', 'A bare boulder, 40 m before it.')),
        row(fig('early-thrown-mine', 'Bare, from 76 m, as early as things should be seen near the top of the mine: only a few red dots.'), fig('early-stop-mine', 'With the stop, from 76 m.'), fig('early-boulder-mine', 'The bare boulder, from 76 m.')),
        ask(6, 'Bare, behind a stop, or both by the seed?', 'both, as for the boulder. How well a bare one shows is then for you to judge in the ride.'),
        '<h2>What every sketch keeps to</h2><ul><li>Each one closes its track: no lean gets a cart past it.</li>'
        '<li>Each one leaves the next lane free, also for a cart that leans toward it.</li>'
        '<li>Hitting it is a crash, as with the boulder. The big explosion is your idea for later and is not planned here.</li>'
        '<li>The sticks are drawn thicker than real ones, or they could not be told apart.</li></ul>'])

def main():
    args = sys.argv[1:]
    out = args[0] if args else os.path.join('screenshots', 'obstacle-sketches')
    only = set(args[1:])
    os.makedirs(out, exist_ok=True)
    todo = [(out,) + j for j in jobs() if not only or j[0] in only]
    with Pool(min(8, os.cpu_count() or 1)) as pool:
        done = list(pool.imap_unordered(draw, todo))
    print(len(done), 'pictures')
    room = {}
    for k in ('standing', 'lying', 'thrown', 'level', 'over', 'off', 'big'):
        o = outline(k)
        room[k] = D.beside(o)
        # what the page promises of every sketch: it closes its track and leaves the next lane free
        for phi in range(-60, 61, 5):
            assert any(D.convex_hit(o, c) for c in D.cart_section(phi)), (k, phi)
        assert min(room[k]) > 0.3, (k, room[k])
        print(f'{k:9s} across {max(p[0] for p in o) - min(p[0] for p in o):.2f} top {max(p[1] for p in o):.2f} next lane {room[k][0]:.2f}, leaning {room[k][1]:.2f}')
    if not only:
        page = D.PAGE.replace('Obstacles: sketches to scale', 'The cart full of TNT: sketches').replace('__BODY__', body(room))
        for name in set(D.re.findall(r'src="([^"]+)"', page)):
            assert os.path.exists(os.path.join(out, name)), name
        with open(os.path.join(out, 'index.html'), 'w', encoding='utf-8') as f:
            f.write(page)

if __name__ == '__main__':
    main()
