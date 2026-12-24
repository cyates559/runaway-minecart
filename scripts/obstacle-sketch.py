# Sketches of obstacles to scale (round `obstacles`, notes/rounds/obstacles.md): the cart, the
# track and the three lanes as flat-shaded pictures from the side, from the front and from the
# seat, with the user's obstacles drawn on top. Nothing here is in the game.
#   python scripts/obstacle-sketch.py [out-folder] [only-this-figure ...] [--proof]
# The page is screenshots/obstacles/index.html (not in git). No packages needed: the pictures are
# drawn by a small depth-buffer painter below and written as PNG.
# Coordinates are the track's: x to the right, y up from the top of the rails, z along the track,
# metres. Sizes are the game's (minecart_gen::timber, track::section, plugins/track.rs,
# hazard_dress.rs, yard/lanes.rs, camera.rs); change them here when they change there.
import math, os, re, struct, sys, zlib

# ---------------------------------------------------------------- the game's sizes
GAUGE_HALF = 0.45
RAIL_HEIGHT = 0.12
TIE_THICKNESS = 0.08
TIE_SPACING = 0.6
TIE_HALF_WIDTH = 0.65
TIE_HALF_LEN = 0.1
FLOOR = -0.6            # the floor beside a bedded track, under the rails
BED_TOP_HALF = 0.85     # the gravel bed: flat to here, a shoulder out to its foot
BED_FOOT_HALF = 1.45
TIMBER = 0.3            # posts and caps of a timber set
SET_CAP_Y = 3.45
FRAME_SPACING = 4.0
FRAME_POST_X = 1.9      # a set's posts, from the middle of the track it stands over
LANES_APART = 2.7
TUBE_RADIUS = 3.5       # a tunnel's section: a circle about an axis this far over the rails
TIMBER_RADIUS = 3.75    # the same where timber sets stand
TUBE_AXIS = 0.8
CART_LENGTH = 1.30
ARM_BACK, ARM_UP = 5.8, 2.0   # the chase camera: behind and above the cart
# The cart's section, as the game tests it against an obstacle (track::section).
WHEEL_BOX = [(-0.50, 0.0), (0.50, 0.0), (0.50, 0.39), (-0.50, 0.39)]
TUB = [(-0.365, 0.355), (0.365, 0.355), (0.50, 1.01), (0.50, 1.10), (-0.50, 1.10), (-0.50, 1.01)]
PHI_DODGE = 25.0        # the roll an obstacle asks for, and the wobble room on top of it
PHI_WOBBLE = 15.0

# Colours (sRGB 0..1), the game's own, lit brighter than the mine so shapes read on a page.
WOOD = (0.50, 0.36, 0.23)       # the cart's planks
CART_STEEL = (0.40, 0.41, 0.46)
TIMBERC = (0.52, 0.35, 0.21)    # posts, caps, ties, beams
TIMBER_END = (0.78, 0.63, 0.42) # fresh wood where a timber broke
STONE = (0.46, 0.44, 0.41)      # density.rs: rock
GRAVEL = (0.42, 0.44, 0.48)     # density.rs: gravel, lit
DIRT = (0.58, 0.48, 0.36)       # density.rs: dirt, lit
STEEL = (0.33, 0.33, 0.36)
RAIL = (0.70, 0.69, 0.68)
RUST = (0.52, 0.30, 0.20)       # steel where it tore
RED = (0.95, 0.16, 0.10)
PAPER = (0.93, 0.92, 0.89)

# ---------------------------------------------------------------- vectors
def add(a, b): return (a[0] + b[0], a[1] + b[1], a[2] + b[2])
def sub(a, b): return (a[0] - b[0], a[1] - b[1], a[2] - b[2])
def mul(a, k): return (a[0] * k, a[1] * k, a[2] * k)
def dot(a, b): return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
def cross(a, b): return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
def norm(a):
    l = math.sqrt(dot(a, a)) or 1.0
    return (a[0] / l, a[1] / l, a[2] / l)

def jit(*key):
    """A steady number in -1..1 from a key, for small differences between like pieces."""
    h = zlib.crc32(repr(key).encode())
    return (h % 20001) / 10000.0 - 1.0

# ---------------------------------------------------------------- solids
class Solid:
    """Flat faces (each a convex ring of points) of one colour. Solids with the same `gid`
    are one thing to the outline pass."""
    def __init__(self, faces, color, gid=None):
        self.faces, self.color, self.gid = faces, color, gid

    def moved(self, fn):
        return Solid([[fn(p) for p in f] for f in self.faces], self.color, self.gid)

BOX_FACES = [(0, 1, 3, 2), (4, 5, 7, 6), (0, 1, 5, 4), (2, 3, 7, 6), (0, 2, 6, 4), (1, 3, 7, 5)]

def box(x0, x1, y0, y1, z0, z1, color, gid=None):
    p = [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]
    return Solid([[p[i] for i in f] for f in BOX_FACES], color, gid)

def obox(c, hx, hy, hz, color, gid=None):
    """A box anywhere: its middle and three half-extent vectors."""
    p = [add(add(add(c, mul(hx, i)), mul(hy, j)), mul(hz, k)) for i in (-1, 1) for j in (-1, 1) for k in (-1, 1)]
    return Solid([[p[i] for i in f] for f in BOX_FACES], color, gid)

def bar(a, b, hw, hh, color, gid=None, up=(0.0, 1.0, 0.0)):
    """A timber or a rod from a to b, hw half across and hh half deep."""
    d = sub(b, a)
    n = norm(d)
    side = cross(up, n)
    if dot(side, side) < 1e-9:
        side = cross((1.0, 0.0, 0.0), n)
    side = norm(side)
    top = norm(cross(n, side))
    return obox(mul(add(a, b), 0.5), mul(d, 0.5), mul(top, hh), mul(side, hw), color, gid)

def prism(ring, axis, lo, hi, color, gid=None):
    """A convex outline pushed along an axis. axis 'z': ring is (x, y); 'x': ring is (z, y);
    'y': ring is (x, z)."""
    def at(p, t):
        if axis == 'z': return (p[0], p[1], t)
        if axis == 'x': return (t, p[1], p[0])
        return (p[0], t, p[1])
    a = [at(p, lo) for p in ring]
    b = [at(p, hi) for p in ring]
    n = len(ring)
    faces = [a, b] + [[a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]] for i in range(n)]
    return Solid(faces, color, gid)

def hull2(bottom, top, color, gid=None):
    """Two rings of the same count joined by their sides (a tapered body)."""
    n = len(bottom)
    faces = [list(bottom), list(top)] + [[bottom[i], bottom[(i + 1) % n], top[(i + 1) % n], top[i]] for i in range(n)]
    return Solid(faces, color, gid)

def ngon(cx, cy, r, n, turn=0.0):
    return [(cx + r * math.cos(turn + 2 * math.pi * k / n), cy + r * math.sin(turn + 2 * math.pi * k / n)) for k in range(n)]

def tint(c, k):
    return (min(1.0, c[0] * k), min(1.0, c[1] * k), min(1.0, c[2] * k))

# ---------------------------------------------------------------- the things of the game
def track(x=0.0, z0=-10.0, z1=60.0, bed=True, gid_rails=None, skip=None, cut=None):
    """One track: rails, ties, and the gravel bed. `skip(z)` true leaves a tie out. `cut` is
    {side: [(za, zb), ...]} (side -1 left, 1 right): lengths of that rail left out."""
    out = []
    if bed:
        ring = [(x - BED_FOOT_HALF, FLOOR - 0.05), (x + BED_FOOT_HALF, FLOOR - 0.05),
                (x + BED_TOP_HALF, -RAIL_HEIGHT - TIE_THICKNESS + 0.02), (x - BED_TOP_HALF, -RAIL_HEIGHT - TIE_THICKNESS + 0.02)]
        z = z0
        while z < z1:
            zb = min(z1, z + 2.0)
            out.append(prism(ring, 'z', z, zb, tint(GRAVEL, 1.0 + 0.05 * jit('bed', x, round(z, 2))), gid=('bed', x)))
            z = zb
    k = math.ceil(z0 / TIE_SPACING)
    while k * TIE_SPACING <= z1:
        z = k * TIE_SPACING
        if not (skip and skip(z)):
            out.append(tie(x, z, k))
        k += 1
    for side in (-1, 1):
        spans, at = [], z0
        for za, zb in sorted((cut or {}).get(side, [])):
            if za > at:
                spans.append((at, min(za, z1)))
            at = max(at, zb)
        if at < z1:
            spans.append((at, z1))
        for za, zb in spans:
            out += rail(x + side * GAUGE_HALF, za, zb, gid=gid_rails or ('rail', x, side))
    return out

def tie(x, z, k=0, half=None, x_mid=None, tilt=0.0, yaw=0.0, drop=0.0):
    """One tie. `half`/`x_mid` make a broken piece of one; tilt (about the track) and yaw in
    degrees and a drop in metres knock it about."""
    w = half if half is not None else TIE_HALF_WIDTH + 0.04 * jit('tw', x, k)
    c = (x if x_mid is None else x_mid, -RAIL_HEIGHT - TIE_THICKNESS / 2 - drop, z)
    t, y = math.radians(tilt), math.radians(yaw)
    ux = (math.cos(t) * math.cos(y), math.sin(t), -math.sin(y) * math.cos(t))
    uz = (math.sin(y), 0.0, math.cos(y))
    uy = cross(uz, ux)
    return obox(c, mul(ux, w), mul(uy, TIE_THICKNESS / 2), mul(uz, TIE_HALF_LEN), tint(TIMBERC, 1.0 + 0.10 * jit('tie', x, k)))

def rail(x, z0, z1, gid=None):
    out = []
    z = z0
    while z < z1 - 1e-9:
        zb = min(z1, z + 2.0)
        out.append(box(x - 0.055, x + 0.055, -RAIL_HEIGHT, -RAIL_HEIGHT + 0.02, z, zb, RAIL, gid))
        out.append(box(x - 0.033, x + 0.033, -RAIL_HEIGHT + 0.02, 0.0, z, zb, RAIL, gid))
        z = zb
    return out

def floor(x0, x1, z0, z1, color=DIRT):
    """The ground beside the tracks, a slab so that flat views show it."""
    out = []
    z = z0
    while z < z1:
        zb = min(z1, z + 2.0)
        out.append(box(x0, x1, FLOOR - 1.5, FLOOR, z, zb, tint(color, 1.0 + 0.05 * jit('floor', round(z, 2))), gid='floor'))
        z = zb
    return out

def walls(x_half, z0, z1, top=4.3, roof=True, sides=(-1, 1)):
    """Rock beside and over a hall, in the game's facets. Left out of side views."""
    out = []
    step = 0.8
    def vx(side, i, j):      # a wall's grid point, pushed in or out a little
        return side * (x_half + 0.22 * jit('wallv', side, i, j))
    i = math.floor(z0 / step)
    rows = int((top - FLOOR) / step) + 1
    while i * step < z1:
        for side in sides:
            for j in range(rows):
                p = [(vx(side, i + a, j + b), FLOOR - 0.1 + (j + b) * step, (i + a) * step) for a, b in ((0, 0), (1, 0), (1, 1), (0, 1))]
                tris = ((p[0], p[1], p[2]), (p[0], p[2], p[3])) if (i + j) % 2 else ((p[0], p[1], p[3]), (p[1], p[2], p[3]))
                for n, t in enumerate(tris):
                    out.append(Solid([list(t)], tint(STONE, 0.92 + 0.07 * jit('wallc', side, i, j, n)), gid='rock'))
        if roof:
            zb = (i + 1) * step
            out.append(Solid([[(-x_half - 0.4, top, i * step), (x_half + 0.4, top, i * step), (x_half + 0.4, top, zb), (-x_half - 0.4, top, zb)]],
                             tint(STONE, 0.72 + 0.06 * jit('roof', i)), gid='rock'))
        i += 1
    return out

def timber_set(z, x_lo, x_hi):
    """One set: a post each side and a cap over them. x_lo, x_hi are the posts' middles."""
    h = TIMBER / 2
    t = tint(TIMBERC, 1.0 + 0.08 * jit('set', round(z, 2)))
    cap_lo = SET_CAP_Y - h
    return [box(x_lo - h, x_lo + h, FLOOR - 0.1, cap_lo, z - h, z + h, t),
            box(x_hi - h, x_hi + h, FLOOR - 0.1, cap_lo, z - h, z + h, t),
            box(x_lo - h - 0.15, x_hi + h + 0.15, cap_lo, cap_lo + TIMBER, z - h, z + h, tint(t, 1.05))]

def lanes(z0=-10.0, z1=70.0, n=3, with_walls=True, own=None):
    """The three lanes as ridden in yard-1: tracks 2.7 m apart under one row of sets. `own` is
    {lane index: keywords for that lane's track()} (ties left out, rails cut)."""
    xs = [LANES_APART * (i - (n - 1) / 2) for i in range(n)]
    out = floor(xs[0] - FRAME_POST_X - 1.0, xs[-1] + FRAME_POST_X + 1.0, z0, z1)
    for i, x in enumerate(xs):
        out += track(x, z0, z1, **((own or {}).get(i, {})))
    k = math.ceil(z0 / FRAME_SPACING)
    while k * FRAME_SPACING <= z1:
        out += timber_set(k * FRAME_SPACING + 2.0, xs[0] - FRAME_POST_X, xs[-1] + FRAME_POST_X)
        k += 1
    if with_walls:
        out += walls(xs[-1] + FRAME_POST_X + 0.55, z0, z1)
    return out

def tunnel(z0=-10.0, z1=70.0, with_walls=True):
    """One track in a timbered tunnel."""
    out = floor(-3.2, 3.2, z0, z1) + track(0.0, z0, z1)
    k = math.ceil(z0 / FRAME_SPACING)
    while k * FRAME_SPACING <= z1:
        out += timber_set(k * FRAME_SPACING + 2.0, -FRAME_POST_X, FRAME_POST_X)
        k += 1
    if with_walls:
        out += walls(2.6, z0, z1, top=3.9)
    return out

def cart(x=0.0, z=0.0, phi_deg=0.0, pivot=0, gid='cart'):
    """The player's cart. phi_deg > 0 lifts the left wheels (it rolls about the right rail),
    < 0 the right ones; `pivot` is set from the sign."""
    out = []
    # Wheels: 0.195 m radius, 0.10 m wide, on the rails; axles 0.385 m either side of the middle.
    for sx in (-1, 1):
        for sz in (-1, 1):
            ring = ngon(sz * 0.385, 0.195, 0.195, 12, math.pi / 12)
            out.append(prism(ring, 'x', sx * GAUGE_HALF - 0.05, sx * GAUGE_HALF + 0.05, CART_STEEL, gid))
    out.append(box(-0.40, 0.40, 0.17, 0.22, -0.40, -0.37, STEEL, gid))
    out.append(box(-0.40, 0.40, 0.17, 0.22, 0.37, 0.40, STEEL, gid))
    for sx in (-1, 1):   # chassis beams
        out.append(box(sx * 0.30 - 0.05, sx * 0.30 + 0.05, 0.24, 0.355, -0.56, 0.56, tint(WOOD, 0.8), gid))
    # The tub: planked, wider and longer at the rim, open on top.
    def ring(hw, hl, y): return [(-hw, y, -hl), (hw, y, -hl), (hw, y, hl), (-hw, y, hl)]
    bo, to = ring(0.365, 0.59, 0.355), ring(0.50, 0.72, 1.01)
    bi, ti = ring(0.295, 0.52, 0.42), ring(0.43, 0.65, 1.01)
    n = 4
    for i in range(n):
        j = (i + 1) % n
        out.append(Solid([[bo[i], bo[j], to[j], to[i]]], tint(WOOD, 1.0 + 0.06 * jit('plank', i)), gid))
        out.append(Solid([[bi[i], bi[j], ti[j], ti[i]]], tint(WOOD, 0.62), gid))
        out.append(Solid([[to[i], to[j], ti[j], ti[i]]], CART_STEEL, gid))
    out.append(Solid([bo], tint(WOOD, 0.7), gid))
    out.append(Solid([bi], tint(WOOD, 0.5), gid))
    for sx in (-1, 1):   # corner caps, 0.09 m over the rim
        for sz in (-1, 1):
            out.append(box(sx * 0.50 - (0.08 if sx > 0 else 0), sx * 0.50 + (0.08 if sx < 0 else 0), 1.01, 1.10,
                           sz * 0.72 - (0.08 if sz > 0 else 0), sz * 0.72 + (0.08 if sz < 0 else 0), CART_STEEL, gid))
    out.append(box(-0.07, 0.07, 0.62, 0.76, 0.66, 0.78, STEEL, gid))        # the headlight
    out.append(box(-0.05, 0.05, 0.64, 0.74, 0.78, 0.79, (1.0, 0.93, 0.7), gid))
    roll = roller(phi_deg)
    return [s.moved(lambda p: (lambda q: (x + q[0], q[1], z + p[2]))(roll((p[0], p[1])))) for s in out]

def roller(phi_deg):
    """The sim's roll of the section about a rail (track::section::cart_polygons)."""
    phi = math.radians(phi_deg)
    px = GAUGE_HALF if phi >= 0 else -GAUGE_HALF
    s, c = math.sin(phi), math.cos(phi)
    return lambda p: (px + (p[0] - px) * c + p[1] * s, -(p[0] - px) * s + p[1] * c)

def cart_section(phi_deg=0.0):
    r = roller(phi_deg)
    return [[r(p) for p in WHEEL_BOX], [r(p) for p in TUB]]

def convex_hit(a, b):
    """Do two convex outlines overlap? (separating axes, as track::section does for a box)"""
    for ring in (a, b):
        n = len(ring)
        for i in range(n):
            ex, ey = ring[(i + 1) % n][0] - ring[i][0], ring[(i + 1) % n][1] - ring[i][1]
            ax, ay = -ey, ex
            pa = [p[0] * ax + p[1] * ay for p in a]
            pb = [p[0] * ax + p[1] * ay for p in b]
            if max(pa) <= min(pb) or max(pb) <= min(pa):
                return False
    return True

def section_test(outlines, side):
    """An obstacle's outlines in the section (convex rings of (x, y), x from the track's
    middle) against the cart: at rest, and leaning away from `side` (-1 left, 1 right) at the
    asked roll and with the wobble room on top. Returns three booleans: hit at rest, clear at
    the asked roll, clear with the wobble."""
    def hits(phi):
        return any(convex_hit(o, c) for o in outlines for c in cart_section(phi))
    sign = 1.0 if side < 0 else -1.0   # an obstacle on the left: lift the left wheels
    return hits(0.0), not hits(sign * PHI_DODGE), not hits(sign * (PHI_DODGE + PHI_WOBBLE))

def buffer_stop(x=0.0, face=0.0, lantern=True, gid='stop'):
    """The game's buffer stop (hazard_dress.rs), the one thing that closes a lane today."""
    out = []
    for side in (-1, 1):
        a, b = sorted((side * 0.44, side * 0.60))
        out.append(box(x + a, x + b, FLOOR, 1.0, face, face + 0.18, TIMBERC, gid))
        out.append(bar((x + side * 0.52, 0.95, face + 0.18), (x + side * 0.52, FLOOR, face + 1.7), 0.07, 0.07, TIMBERC, gid))
    out.append(box(x - 0.68, x + 0.68, 0.45, 0.80, face - 0.02, face + 0.20, tint(TIMBERC, 1.08), gid))
    out.append(box(x - 0.50, x + 0.50, 0.48, 0.77, face - 0.06, face - 0.02, STEEL, gid))
    if lantern:
        zc = face + 0.09
        out.append(box(x - 0.15, x + 0.15, 0.80, 0.84, zc - 0.15, zc + 0.15, STEEL, gid))
        out.append(box(x - 0.13, x + 0.13, 0.84, 1.20, zc - 0.13, zc + 0.13, RED, 'lantern'))
        out.append(box(x - 0.17, x + 0.17, 1.20, 1.26, zc - 0.17, zc + 0.17, STEEL, gid))
    return out

# ---------------------------------------------------------------- the mine's rock
def turn(v, axis, deg):
    """v turned about a unit axis."""
    a = math.radians(deg)
    c, s_ = math.cos(a), math.sin(a)
    return add(add(mul(v, c), mul(cross(axis, v), s_)), mul(axis, dot(axis, v) * (1 - c)))

def noise3(seed, x, y, z):
    """Smooth noise in -1..1."""
    xi, yi, zi = math.floor(x), math.floor(y), math.floor(z)
    fx, fy, fz = x - xi, y - yi, z - zi
    fx, fy, fz = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy), fz * fz * (3 - 2 * fz)
    def v(i, j, k): return jit(seed, xi + i, yi + j, zi + k)
    def lerp(a, b, t): return a + (b - a) * t
    return lerp(lerp(lerp(v(0, 0, 0), v(1, 0, 0), fx), lerp(v(0, 1, 0), v(1, 1, 0), fx), fy),
                lerp(lerp(v(0, 0, 1), v(1, 0, 1), fx), lerp(v(0, 1, 1), v(1, 1, 1), fx), fy), fz)

TETS = [(0, 1, 3, 7), (0, 1, 5, 7), (0, 2, 3, 7), (0, 2, 6, 7), (0, 4, 5, 7), (0, 4, 6, 7)]

def lattice(solid, lo, hi, cell):
    """The game's rock surface (mesh.rs, the lattice style): only whether each grid point is
    rock counts, every cube is six tetrahedra, and the surface cuts their edges at the middle.
    `solid(i, j, k)` over grid points lo..hi. Returns (face, outward normal) pairs, in metres."""
    sign = {}
    def at(i, j, k):
        key = (i, j, k)
        if key not in sign:
            sign[key] = bool(solid(i, j, k))
        return sign[key]
    faces = []
    for i in range(lo[0], hi[0]):
        for j in range(lo[1], hi[1]):
            for k in range(lo[2], hi[2]):
                corner = [(i + (b & 1), j + ((b >> 1) & 1), k + ((b >> 2) & 1)) for b in range(8)]
                ins = [at(*c) for c in corner]
                if all(ins) or not any(ins):
                    continue
                for tet in TETS:
                    a = [corner[t] for t in tet if ins[t]]
                    o = [corner[t] for t in tet if not ins[t]]
                    if not a or not o:
                        continue
                    def mid(p, q): return ((p[0] + q[0]) * cell / 2, (p[1] + q[1]) * cell / 2, (p[2] + q[2]) * cell / 2)
                    if len(a) == 1:
                        f = [mid(a[0], q) for q in o]
                    elif len(o) == 1:
                        f = [mid(o[0], q) for q in a]
                    else:
                        f = [mid(a[0], o[0]), mid(a[0], o[1]), mid(a[1], o[1]), mid(a[1], o[0])]
                    cen = mul((sum(p[0] for p in f), sum(p[1] for p in f), sum(p[2] for p in f)), 1.0 / len(f))
                    n = norm(cross(sub(f[1], f[0]), sub(f[2], f[0])))
                    ref = mul((sum(p[0] for p in a), sum(p[1] for p in a), sum(p[2] for p in a)), cell / len(a))
                    if dot(n, sub(ref, cen)) > 0:
                        n = mul(n, -1.0)
                    faces.append((f, n))
    return faces

def rock_color(key, normal, dirt=0.0):
    """A face of rock as the game shades it: one colour a face, a little different each, and
    (where asked) dirt on what faces up."""
    c = tint(STONE, 1.0 + 0.09 * jit('rockface', key))
    up = max(0.0, min(1.0, (normal[1] - 0.55) / 0.3)) * dirt
    return (c[0] + (DIRT[0] - c[0]) * up, c[1] + (DIRT[1] - c[1]) * up, c[2] + (DIRT[2] - c[2]) * up)

def boulder(seed, across=2.0, high=1.6, long=None, x=0.0, z=0.0, cell=0.8, sunk=0.3, gid='boulder', bottom=None, tumble=180.0):
    """A boulder of the mine's own rock lying on a track: a lump, different for every seed,
    cut into the same facets as the walls. It has tumbled, so its facets lie at any angle.
    `across` and `long` in metres, `high` over the top of the rails; `sunk` is how far it
    goes into the floor. Returns the solids and its points in the section (x from the track's
    middle), for tests against a cart beside it."""
    long = long or across * (1.0 + 0.2 * jit(seed, 'long'))
    # a turn about three axes from the seed
    ax = norm((jit(seed, 'ax'), jit(seed, 'ay'), jit(seed, 'az')))
    ang = tumble * jit(seed, 'ang')
    e = [turn(v, ax, ang) for v in ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))]
    def place(g):   # a point of the boulder's grid, in metres about its middle
        return add(add(mul(e[0], g[0] + off[0]), mul(e[1], g[1] + off[1])), mul(e[2], g[2] + off[2]))
    bottom = FLOOR - sunk if bottom is None else bottom
    want = (across, high - bottom, long)
    cell = min(cell, min(want) / 2.6)          # a small rock needs facets small enough to have a shape
    off = (0.5 * cell * jit(seed, 'ox'), 0.5 * cell * jit(seed, 'oy'), 0.5 * cell * jit(seed, 'oz'))
    r = [want[0] / 2, want[1] / 2, want[2] / 2]
    faces, kept = [], []
    for attempt in range(9):
        def raw(i, j, k):
            p = place((i * cell, j * cell, k * cell))
            d = math.sqrt((p[0] / r[0]) ** 2 + (p[1] / r[1]) ** 2 + (p[2] / r[2]) ** 2)
            lump = 0.13 * noise3(seed, p[0] / (0.8 * across), p[1] / (0.8 * across) + 7.3, p[2] / (0.8 * across)) \
                + 0.07 * noise3((seed, 2), p[0] / (0.35 * across), p[1] / (0.35 * across), p[2] / (0.35 * across) + 3.1)
            return d < 1.0 + lump + 0.05 * jit(seed, 'dither', i, j, k)
        n = int(max(r) * 1.7 / cell) + 2
        # one piece only: the grid points of rock that hang together with the middle's
        rng = range(-n, n + 1)
        rock = {(i, j, k) for i in rng for j in rng for k in rng if raw(i, j, k)}
        whole, todo = set(), [min(rock, key=lambda g: g[0] ** 2 + g[1] ** 2 + g[2] ** 2)] if rock else []
        while todo:
            g = todo.pop()
            if g in whole:
                continue
            whole.add(g)
            for d in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)):
                q = (g[0] + d[0], g[1] + d[1], g[2] + d[2])
                if q in rock and q not in whole:
                    todo.append(q)
        solid = lambda i, j, k: (i, j, k) in whole
        faces = [([place(q) for q in f], add(add(mul(e[0], nr[0]), mul(e[1], nr[1])), mul(e[2], nr[2])))
                 for f, nr in lattice(solid, (-n, -n, -n), (n, n, n), cell)]
        if not faces:
            r = [v * 1.3 for v in r]
            faces = kept
            continue
        kept = faces
        pts = [q for f, _ in faces for q in f]
        got = [max(q[a] for q in pts) - min(q[a] for q in pts) for a in range(3)]
        if all(abs(got[a] - want[a]) < 0.06 * want[a] for a in range(3)):
            break
        r = [r[a] * (1.0 + 0.7 * (want[a] / got[a] - 1.0)) for a in range(3)]
    # set it down: its middle over the track's, its top `high` over the rails, and the last
    # few per cent of size made exact
    pts = [q for f, _ in faces for q in f]
    lo = [min(q[a] for q in pts) for a in range(3)]
    hi = [max(q[a] for q in pts) for a in range(3)]
    k = [want[a] / (hi[a] - lo[a]) for a in range(3)]
    def down(q):
        return (x + (q[0] - (lo[0] + hi[0]) / 2) * k[0], bottom + (q[1] - lo[1]) * k[1], z + (q[2] - (lo[2] + hi[2]) / 2) * k[2])
    out, xs = [], []
    for f, nrm in faces:
        w = [down(q) for q in f]
        if max(q[1] for q in w) < bottom + 0.02:
            continue
        key = (seed, round(w[0][0] - x, 2), round(w[0][1], 2), round(w[0][2] - z, 2), len(out))
        out.append(Solid([w], rock_color(key, nrm), gid))
        xs += [(q[0] - x, q[1]) for q in w if q[1] > FLOOR]
    return out, xs

def extent(solids):
    """The box a list of solids fills: ((x0, x1), (y0, y1), (z0, z1))."""
    pts = [p for s in solids for f in s.faces for p in f]
    return tuple((min(p[a] for p in pts), max(p[a] for p in pts)) for a in range(3))

# ---------------------------------------------------------------- steel and timber that broke
def bend(pts, heading, axis, radius, deg, n=6):
    """Carry a line on from its last point: an arc of `deg` about `axis` with this radius.
    Returns the new heading. A straight piece is `radius` None and `deg` the length."""
    p = pts[-1]
    if radius is None:
        pts.append(add(p, mul(heading, deg)))
        return heading
    step = math.radians(abs(deg)) * radius / n
    for _ in range(n):
        heading = norm(turn(heading, axis, deg / n))
        p = add(p, mul(heading, step))
        pts.append(p)
    return heading

def rail_line(pts, gid='bent', color=RAIL, end=True):
    """A rail along a line of points (their height is the rail's top)."""
    out = []
    for a, b in zip(pts, pts[1:]):
        lo = (0.0, -RAIL_HEIGHT / 2, 0.0)
        out.append(bar(add(a, lo), add(b, lo), 0.036, RAIL_HEIGHT / 2, color, gid))
    if end and len(pts) > 1:      # the torn end, rusty
        a, b = pts[-2], pts[-1]
        d = norm(sub(b, a))
        lo = (0.0, -RAIL_HEIGHT / 2, 0.0)
        out.append(bar(add(b, lo), add(add(b, lo), mul(d, 0.02)), 0.038, RAIL_HEIGHT / 2 + 0.002, RUST, gid))
    return out

def splinters(p, heading, w, h, seed, n=3, gid=None, long=0.45):
    """The broken end of a timber: a few spikes of fresh wood on from point p along heading
    (p is the middle of the timber's section there, w and h its half sizes)."""
    side = norm(cross((0.0, 1.0, 0.0), heading)) if abs(heading[1]) < 0.95 else (1.0, 0.0, 0.0)
    up = cross(heading, side)
    out = []
    for k in range(n):
        a0 = -w + 2 * w * k / n
        a1 = a0 + 2 * w / n
        l = long * (0.35 + 0.65 * abs(jit(seed, 'spl', k)))
        tip_u = (a0 + a1) / 2 + 0.3 * w * jit(seed, 'splu', k)
        tip_v = h * 0.6 * jit(seed, 'splv', k)
        base = [add(add(p, mul(side, u)), mul(up, v)) for u, v in ((a0, -h), (a1, -h), (a1, h), (a0, h))]
        tip = add(add(add(p, mul(heading, l)), mul(side, tip_u)), mul(up, tip_v))
        faces = [base] + [[base[i], base[(i + 1) % 4], tip] for i in range(4)]
        out.append(Solid(faces, tint(TIMBER_END, 1.0 + 0.08 * jit(seed, 'splc', k)), gid))
    return out

# ---------------------------------------------------------------- the user's obstacles
def hull(points):
    """The convex outline of points in the section."""
    pts = sorted(set((round(x, 3), round(y, 3)) for x, y in points))
    if len(pts) < 3:
        return pts
    def half(seq):
        h = []
        for q in seq:
            while len(h) >= 2 and (h[-1][0] - h[-2][0]) * (q[1] - h[-2][1]) - (h[-1][1] - h[-2][1]) * (q[0] - h[-2][0]) <= 0:
                h.pop()
            h.append(q)
        return h
    lo, up = half(pts), half(reversed(pts))
    return lo[:-1] + up[:-1]

def span_at(ring, y):
    """Where a convex outline is at height y: (x_min, x_max) or None."""
    xs = []
    n = len(ring)
    for i in range(n):
        (x0, y0), (x1, y1) = ring[i], ring[(i + 1) % n]
        if (y0 <= y <= y1) or (y1 <= y <= y0):
            xs.append(x0 if y1 == y0 else x0 + (y - y0) * (x1 - x0) / (y1 - y0))
            if y1 == y0:
                xs.append(x1)
    return (min(xs), max(xs)) if xs else None

def beside(outline, lanes_apart=LANES_APART):
    """How far a thing on one track (its convex outline in the section, x from that track's
    middle) stays from a cart in the next lane on either side: at rest, and up on two wheels
    leaning toward it at 40 degrees (the dodge and its wobble room). Metres, the nearer side;
    negative means they touch."""
    res = []
    for phi in (0.0, PHI_DODGE + PHI_WOBBLE):
        gap = 1e9
        for side in (-1, 1):
            # the cart in the lane on that side, mirrored so that it leans toward the thing
            rings = [[(side * lanes_apart - side * x, y) for x, y in ring] for ring in cart_section(phi)]
            y = 0.0
            while y < 3.0:
                o = span_at(outline, y)
                if o:
                    for ring in rings:
                        c = span_at(ring, y)
                        if c:
                            gap = min(gap, c[0] - o[1] if side > 0 else o[0] - c[1])
                y += 0.02
        res.append(gap)
    return res

def boulder_track(seed, across, high, mangle='snapped', x=0.0, zb=0.0, cell=0.8):
    """A boulder fallen on both rails of the track at x, and what it did to the track: the
    keywords for that track() (ties left out, rails cut) and the solids to add."""
    rock, outline = boulder(seed, across, high, x=x, z=zb, cell=cell)
    (_, _), (_, top), (za, zc) = extent(rock)
    out = list(rock)
    UP = (0.0, 1.0, 0.0)
    def down(h): return norm(cross(UP, (h[0], 0.0, h[2])))
    cut = {}
    for side in (-1, 1):
        xr = x + side * GAUGE_HALF
        g = ('bent', x, side)
        j = jit(seed, 'rail', side)
        if mangle == 'pressed':
            # driven down into the bed, both ways out from under the rock
            for z_from, h in ((za - 1.1, (0.0, 0.0, 1.0)), (zc + 1.1, (0.0, 0.0, -1.0))):
                pts = [(xr, 0.0, z_from)]
                h = bend(pts, h, down(h), 3.0, 9 + 2 * j)
                bend(pts, h, None, None, 1.3)
                out += rail_line(pts, g, end=False)
            cut[side] = [(za - 1.1, zc + 1.1)]
        elif mangle == 'snapped':
            # broken short of the rock, the ends sprung up and a little outward
            near = za - (0.45 if side < 0 else 0.95) - 0.2 * abs(j)
            pts = [(xr, 0.0, near - 1.5)]
            h = (0.0, 0.0, 1.0)
            h = bend(pts, h, down(h), 1.5, -(22 + 8 * j), 4)
            h = bend(pts, h, UP, 1.2, side * (14 + 6 * j), 3)
            bend(pts, h, down(h), 0.9, -(20 - 6 * j), 4)
            out += rail_line(pts, g)
            far = zc + (0.7 if side < 0 else 0.4)
            pts = [(xr, 0.0, far + 1.2)]
            h = (0.0, 0.0, -1.0)
            h = bend(pts, h, down(h), 1.6, -(18 - 6 * j), 4)
            bend(pts, h, UP, 1.0, -side * 10, 2)
            out += rail_line(pts, g)
            cut[side] = [(near - 1.5, far + 1.2)]
        else:   # 'torn': one rail ripped off its ties and thrown aside, the other humped
            if side < 0:
                pts = [(xr, 0.0, za - 3.6)]
                h = (0.0, 0.0, 1.0)
                h = bend(pts, h, UP, 4.0, side * 20, 5)
                h = bend(pts, h, down(h), 6.0, 5, 3)
                bend(pts, h, None, None, 1.6)
                out += rail_line(pts, g)
                cut[side] = [(za - 3.6, zc + 0.5)]
            else:
                pts = [(xr, 0.0, za - 2.4)]
                h = (0.0, 0.0, 1.0)
                h = bend(pts, h, down(h), 2.4, -15, 4)
                h = bend(pts, h, down(h), 0.9, 42, 6)
                bend(pts, h, None, None, 1.5)
                out += rail_line(pts, g, end=False)
                cut[side] = [(za - 2.4, zc + 0.5)]
    # the ties round it: gone under the rock, knocked about beside it, one snapped
    lo, hi = za - 2.1, zc + (1.4 if mangle != 'torn' else 0.3)
    k = math.ceil(lo / TIE_SPACING)
    first = True
    while k * TIE_SPACING < hi:
        z = k * TIE_SPACING
        if z < za - 0.1 or z > zc + 0.1:
            near = max(0.0, 1.0 - min(abs(z - za), abs(z - zc)) / 2.0)
            if first and z > za - 0.75:
                first = False
                for sd in (-1, 1):   # snapped in two
                    xm = x + sd * 0.38
                    out.append(tie(x, z, k, half=0.27, x_mid=xm, tilt=-sd * 14, yaw=sd * 9, drop=0.02))
                    out += splinters((xm - sd * 0.26, -RAIL_HEIGHT - TIE_THICKNESS / 2 + 0.06, z + sd * 0.04), (-sd * 0.97, 0.24, 0.0), TIE_HALF_LEN, TIE_THICKNESS / 2, (seed, k, sd), long=0.22)
            else:
                out.append(tie(x, z, k, tilt=9 * near * jit(seed, 'tt', k), yaw=8 * near * jit(seed, 'ty', k), drop=0.03 * near))
        k += 1
    return dict(skip=lambda z: lo <= z < hi, cut=cut), out, outline

def in_ring(ring, p):
    """Is a point inside a convex outline?"""
    sign = 0
    n = len(ring)
    for i in range(n):
        (x0, y0), (x1, y1) = ring[i], ring[(i + 1) % n]
        c = (x1 - x0) * (p[1] - y0) - (y1 - y0) * (p[0] - x0)
        if abs(c) > 1e-12:
            if sign and (c > 0) != (sign > 0):
                return False
            sign = 1 if c > 0 else -1
    return True

def lifted_clear(points, side, phis=(8.0, 15.0, 30.0)):
    """Do points of the section (x from the track's middle, y over the rails) stay out of a
    cart that rides the other rail with the wheels on `side` lifted, at each of these rolls?
    (15 degrees is what the game asks at a missing rail; 8 and 30 are its wobble room.)"""
    sign = 1.0 if side < 0 else -1.0
    for phi in phis:
        for ring in cart_section(sign * phi):
            if any(in_ring(ring, q) for q in points):
                return False
    return True

GAP_PHI = 15.0

def gap_track(kind, x=0.0, z0=0.0, z1=8.0, side=-1, seed=5, timber=False):
    """One rail missing from z0 to z1 (the left one for side -1), its two ends mangled one of
    three ways. Returns the keywords for that track(), the solids to add, and the points of
    the bent steel in the section (for the test against the lifted wheels)."""
    UP = (0.0, 1.0, 0.0)
    def down(h): return norm(cross(UP, (h[0], 0.0, h[2])))
    xr = x + side * GAUGE_HALF
    g = ('bent', x, side)
    out, lines = [], []
    if kind == 'down':
        # the last metre and a half hangs down, at both ends
        for z_from, h in ((z0 - 1.5, (0.0, 0.0, 1.0)), (z1 + 1.5, (0.0, 0.0, -1.0))):
            pts = [(xr, 0.0, z_from)]
            h = bend(pts, h, down(h), 1.7, 30 if timber else 24, 6)
            bend(pts, h, None, None, 0.7 if timber else 0.45)
            lines.append(pts)
        cut = [(z0 - 1.5, z1 + 1.5)]
    elif kind == 'side':
        # curled outward and a little down, flat, at both ends
        for z_from, h, sgn in ((z0 - 1.7, (0.0, 0.0, 1.0), 1), (z1 + 1.4, (0.0, 0.0, -1.0), -1)):
            pts = [(xr, 0.0, z_from)]
            h = bend(pts, h, UP, 1.4, sgn * side * 58, 7)
            h = bend(pts, h, down(h), 2.0, 9, 2)
            bend(pts, h, None, None, 0.25)
            lines.append(pts)
        cut = [(z0 - 1.7, z1 + 1.4)]
    else:
        # snapped off: a short kinked stub at each end, and the broken length lying beside
        for z_from, h, sgn in ((z0 - 0.7, (0.0, 0.0, 1.0), 1), (z1 + 0.9, (0.0, 0.0, -1.0), -1)):
            pts = [(xr, 0.0, z_from)]
            h = bend(pts, h, UP, 0.7, sgn * side * 26, 3)
            h = bend(pts, h, down(h), 0.8, 14, 2)
            lines.append(pts)
        lo = -RAIL_HEIGHT + 0.06 if not timber else None
        if not timber:
            a = (x + side * 0.98, -0.07, z0 + 0.9)
            m = (x + side * 0.80, -0.07, z0 + 2.3)
            b = (x + side * 0.84, -0.07, z0 + 3.9)
            lines.append([a, m, b])
        cut = [(z0 - 0.7, z1 + 0.9)]
    pts_all = []
    for pts in lines:
        out += rail_line(pts, g)
        pts_all += [(q[0] - x, q[1]) for q in pts] + [(q[0] - x, q[1] - RAIL_HEIGHT) for q in pts]
    # inside the gap only the kept rail's half of each tie is left, its end broken
    k = math.ceil((z0 - 0.3) / TIE_SPACING)
    while k * TIE_SPACING < z1 + 0.3:
        z = k * TIE_SPACING
        reach = 0.05 + 0.12 * abs(jit(seed, 'stub', k))      # how far past the middle the stub goes
        x_in, x_out = x + side * reach, x - side * (TIE_HALF_WIDTH + 0.03)
        out.append(tie(x, z, k, half=abs(x_out - x_in) / 2, x_mid=(x_in + x_out) / 2))
        out += splinters((x_in, -RAIL_HEIGHT - TIE_THICKNESS / 2, z), (float(side), 0.0, 0.0), TIE_HALF_LEN, TIE_THICKNESS / 2, (seed, k), long=0.2)
        k += 1
    return dict(skip=lambda z: z0 - 0.3 <= z < z1 + 0.3, cut={side: cut}), out, pts_all

def fallen_rocks(kind, x=0.0, z0=0.0, side=-1, seed=11):
    """Rocks of the mine's own stuff that fell over one rail (the left for side -1): what the
    low rock on the wall's side becomes. Three ways. Returns the solids and each rock's
    outline in the section."""
    out, rings = [], []
    def rock(n, across, high, dx, dz, long=None, cell=0.3, bottom=-0.26, tumble=180.0):
        sol, pts = boulder((seed, kind, n), across, high, long=long, x=x + side * dx, z=z0 + dz, cell=cell, bottom=bottom, gid=('rocks', n), tumble=tumble)
        out.extend(sol)
        rings.append(hull([(q[0] + side * dx, q[1]) for q in pts if q[1] > -0.2]))
    # Each rock is the top of a lump whose lower half is in the ground, so nothing overhangs.
    if kind == 'slide':
        # a tongue of rubble from the wall's side: big at the back, small and low over the rail
        rock(0, 1.9, 1.15, 2.35, 1.7, long=2.6, cell=0.5, bottom=FLOOR - 1.3)
        rock(1, 1.5, 0.85, 2.05, 3.9, long=1.9, cell=0.5, bottom=FLOOR - 1.1)
        rock(7, 1.3, 0.70, 2.15, -0.4, long=1.6, cell=0.5, bottom=FLOOR - 1.0)
        rock(2, 1.0, 0.50, 1.30, 0.5, long=1.2, cell=0.35, bottom=FLOOR - 0.5)
        rock(3, 0.9, 0.42, 1.20, 2.8, long=1.3, cell=0.35, bottom=FLOOR - 0.5)
        rock(4, 0.60, 0.24, 0.55, 1.3, long=0.9, bottom=-0.62)
        rock(5, 0.52, 0.22, 0.52, 2.3, long=0.7, bottom=-0.6)
        rock(6, 0.46, 0.20, 0.50, 3.4, long=0.6, bottom=-0.55)
    elif kind == 'loose':
        # a handful from the roof: lumps on and beside the one rail, nothing from the wall
        rock(0, 0.62, 0.25, 0.52, 0.4, long=0.8, bottom=-0.62)
        rock(1, 0.50, 0.22, 0.47, 1.6, long=0.6, bottom=-0.58)
        rock(2, 0.85, 0.48, 1.10, 1.1, long=1.0, cell=0.35, bottom=FLOOR - 0.5)
        rock(3, 0.56, 0.24, 0.53, 2.7, long=0.9, bottom=-0.62)
        rock(4, 0.75, 0.40, 1.05, 3.0, long=0.8, cell=0.35, bottom=FLOOR - 0.45)
    else:
        # one slab that came down flat and lies across the rail
        rock(0, 1.7, 0.26, 1.05, 1.8, long=3.2, cell=0.4, bottom=-0.9, tumble=9.0)
    return out, rings

POST_X, CAP_HALF, STRINGER_W, BENT_SPACING = 1.2, 1.35, 0.26, 4.0   # minecart_gen::timber, ballast.rs
TIE_UNDER = -RAIL_HEIGHT - TIE_THICKNESS

def trestle_gap(kind, z0=0.0, z1=8.0, side=-1, ground=-4.4, za=-10.0, zb=18.0, seed=21):
    """A track on a trestle with one rail missing from z0 to z1, and the timber under the gap
    damaged one of three ways: 'stringer' (the beam under the missing rail is gone too),
    'bent' (the frames under the gap lost their side as well), 'bite' (the same, and the
    broken edge runs in round bites). Returns the whole scene but the cart."""
    kw, out, pts = gap_track('down', z0=z0, z1=z1, side=side, seed=seed, timber=True)
    h = TIMBER / 2
    cap_y = TIE_UNDER - h
    wood = lambda *key: tint(TIMBERC, 0.95 + 0.09 * jit('tr', *key))
    if kind == 'bite':
        # the stubs of the ties follow four round bites
        out = [s_ for s_ in out if s_.gid == ('bent', 0.0, side)]
        k = math.ceil((z0 - 0.3) / TIE_SPACING)
        while k * TIE_SPACING < z1 + 0.3:
            z = k * TIE_SPACING
            arc = abs(math.sin(math.pi * (z - z0) / ((z1 - z0) / 4)))
            x_in, x_out = side * (0.30 - 0.42 * arc), -side * (TIE_HALF_WIDTH + 0.03)
            out.append(tie(0.0, z, k, half=abs(x_out - x_in) / 2, x_mid=(x_in + x_out) / 2))
            out += splinters((x_in, -RAIL_HEIGHT - TIE_THICKNESS / 2, z), (float(side), 0.0, 0.0), TIE_HALF_LEN, TIE_THICKNESS / 2, (seed, k), long=0.14)
            k += 1
    scene = [box(-9, 9, ground - 1.5, ground, za, zb, DIRT, gid='floor')]
    scene += track(0.0, za, zb, bed=False, **kw) + out
    # the stringers: the one under the kept rail whole, the other broken off at the gap
    xs = -side * GAUGE_HALF
    scene.append(box(xs - STRINGER_W / 2, xs + STRINGER_W / 2, TIE_UNDER - TIMBER + 0.03, TIE_UNDER - 0.01, za, zb, wood('str', 1)))
    xm = side * GAUGE_HALF
    for a, b, heading in ((za, z0 - 0.9, 1.0), (z1 + 0.9, zb, -1.0)):
        scene.append(box(xm - STRINGER_W / 2, xm + STRINGER_W / 2, TIE_UNDER - TIMBER + 0.03, TIE_UNDER - 0.01, a, b, wood('str', 0)))
        end = b if heading > 0 else a
        scene += splinters((xm, cap_y, end), (0.0, -0.12, heading), STRINGER_W / 2, h, (seed, 'str', heading), long=0.7)
    # the bents
    k = math.ceil((za + 2.0) / BENT_SPACING)
    while k * BENT_SPACING + 2.0 < zb:
        z = k * BENT_SPACING + 2.0
        k += 1
        hurt = kind != 'stringer' and z0 < z < z1
        foot = ground - 0.6
        # the sill and the post on the kept rail's side always stand
        scene.append(box(-POST_X - TIMBER, POST_X + TIMBER, ground, ground + TIMBER, z - h - 0.03, z + h + 0.03, wood('sill', z)))
        scene.append(box(-side * POST_X - h, -side * POST_X + h, foot, TIE_UNDER - TIMBER, z - h, z + h, wood('post', z, 0)))
        y_hi, y_lo = TIE_UNDER - TIMBER - 0.25, ground + 0.35
        def brace(x_top, x_bot, dz, part=1.0, key=0):
            a = (x_top, y_hi, z + dz)
            b = (x_top + (x_bot - x_top) * part, y_hi + (y_lo - y_hi) * part, z + dz)
            return a, b, bar(a, b, 0.1, 0.06, wood('brace', z, key), up=(0.0, 0.0, 1.0))
        if not hurt:
            scene.append(box(-CAP_HALF, CAP_HALF, TIE_UNDER - TIMBER, TIE_UNDER, z - h, z + h, wood('cap', z)))
            scene.append(box(side * POST_X - h, side * POST_X + h, foot, TIE_UNDER - TIMBER, z - h, z + h, wood('post', z, 1)))
            scene.append(brace(-POST_X, POST_X, -0.18, key=0)[2])
            scene.append(brace(POST_X, -POST_X, 0.18, key=1)[2])
            continue
        # the cap broken off past the middle, the post on that side snapped, a brace hanging
        j = jit(seed, 'hurt', z)
        cx = side * (0.05 + 0.25 * abs(j))
        lo, hi = sorted((cx, -side * CAP_HALF))
        scene.append(box(lo, hi, TIE_UNDER - TIMBER, TIE_UNDER, z - h, z + h, wood('cap', z)))
        scene += splinters((cx, cap_y, z), (float(side), -0.15, 0.0), h, h, (seed, 'cap', z), long=0.6)
        stump = ground + 1.1 + 0.7 * abs(j)
        scene.append(box(side * POST_X - h, side * POST_X + h, foot, stump, z - h, z + h, wood('post', z, 1)))
        scene += splinters((side * POST_X, stump, z), (0.1 * side, 1.0, 0.0), h, h, (seed, 'post', z), long=0.7)
        # the brace from the kept post's top goes down to the stump's foot and stays; the one
        # from the lost post's top is broken off part of the way up from the kept post's foot
        scene.append(brace(-side * POST_X, side * POST_X, -0.18 * side, key=0)[2])
        a, b, _ = brace(side * POST_X, -side * POST_X, 0.18 * side, key=1)
        keep = 0.45 + 0.15 * j
        m = add(a, mul(sub(b, a), 1.0 - keep))
        scene.append(bar(m, b, 0.1, 0.06, wood('brace', z, 1), up=(0.0, 0.0, 1.0)))
        scene += splinters(m, norm(sub(a, b)), 0.06, 0.1, (seed, 'brace', z), long=0.4)
    return scene, pts

# ---------------------------------------------------------------- views
class Ortho:
    """A flat view: `u` to the right of the picture, `v` up, seen along `into`."""
    def __init__(self, origin, u, v, into, ppm, w, h):
        self.o, self.u, self.v, self.into, self.ppm, self.w, self.h = origin, u, v, into, ppm, w, h
    def view_dir(self, p): return mul(self.into, -1.0)
    def dist(self, p): return 0.0
    def pt(self, p):
        d = sub(p, self.o)
        return (dot(d, self.u) * self.ppm, self.h - dot(d, self.v) * self.ppm)
    def poly(self, f):
        out = []
        for p in f:
            d = sub(p, self.o)
            out.append((dot(d, self.u) * self.ppm, self.h - dot(d, self.v) * self.ppm, -dot(d, self.into)))
        return out

def side_view(z0, z1, y0, y1, ppm=150, from_right=False):
    """From beside the track; the cart travels to the right (to the left when seen from the
    right-hand side)."""
    w, h = int((z1 - z0) * ppm), int((y1 - y0) * ppm)
    if from_right:
        return Ortho((0, y0, z1), (0, 0, -1), (0, 1, 0), (-1, 0, 0), ppm, w, h)
    return Ortho((0, y0, z0), (0, 0, 1), (0, 1, 0), (1, 0, 0), ppm, w, h)

def front_view(x0, x1, y0, y1, ppm=110):
    """Along the track, as the rider looks."""
    return Ortho((x0, y0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1), ppm, int((x1 - x0) * ppm), int((y1 - y0) * ppm))

def top_view(z0, z1, x0, x1, ppm=60):
    """From above; the cart travels to the right, its right-hand side is at the bottom."""
    return Ortho((x1, 0, z0), (0, 0, 1), (-1, 0, 0), (0, -1, 0), ppm, int((z1 - z0) * ppm), int((x1 - x0) * ppm))

class Persp:
    def __init__(self, eye, target, fov_deg=70.0, w=1280, h=720, near=0.25):
        self.eye, self.w, self.h, self.near = eye, w, h, near
        self.f = norm(sub(target, eye))
        self.r = norm(cross((0.0, 1.0, 0.0), self.f))
        self.up = cross(self.f, self.r)
        self.F = (h / 2) / math.tan(math.radians(fov_deg) / 2)
    def view_dir(self, p): return norm(sub(self.eye, p))
    def dist(self, p):
        d = sub(p, self.eye)
        return math.sqrt(dot(d, d))
    def cam(self, p):
        d = sub(p, self.eye)
        return (dot(d, self.r), dot(d, self.up), dot(d, self.f))
    def pt(self, p):
        c = self.cam(p)
        if c[2] < self.near:
            return None
        return (self.w / 2 + c[0] / c[2] * self.F, self.h / 2 - c[1] / c[2] * self.F)
    def poly(self, f):
        cs = [self.cam(p) for p in f]
        out, n = [], len(cs)
        for i in range(n):               # cut by the near plane
            a, b = cs[i], cs[(i + 1) % n]
            ina, inb = a[2] >= self.near, b[2] >= self.near
            if ina:
                out.append(a)
            if ina != inb:
                t = (self.near - a[2]) / (b[2] - a[2])
                out.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, self.near))
        if len(out) < 3:
            return None
        return [(self.w / 2 + c[0] / c[2] * self.F, self.h / 2 - c[1] / c[2] * self.F, 1.0 / c[2]) for c in out]

def seat_view(cart_z=0.0, lane_x=0.0, w=1280, h=720, zoom=1.0):
    """What the player sees: the chase camera behind and above the cart, looking down the
    track. The game widens its view with speed (62 to 84 degrees); this is about 20 m/s.
    `zoom` 2 is the middle half of the screen, enlarged."""
    v = Persp((lane_x, ARM_UP, cart_z - ARM_BACK), (lane_x, 0.6, cart_z + 14.0), 74.0, w, h)
    v.F *= zoom
    return v

# ---------------------------------------------------------------- the painter
LIGHT = norm((-0.45, 0.80, -0.40))
AMBIENT = 0.50

class Canvas:
    def __init__(self, w, h, bg):
        self.w, self.h = w, h
        self.q = [-1e30] * (w * h)     # nearness: larger is nearer
        self.c = [bg] * (w * h)
        self.i = [0] * (w * h)

    def fill(self, pts, col, oid):
        w, h = self.w, self.h
        ys = [p[1] for p in pts]
        y0 = max(0, int(math.ceil(min(ys) - 0.5)))
        y1 = min(h - 1, int(math.floor(max(ys) - 0.5)))
        if y0 > y1:
            return
        xa, ya, qa = pts[0]
        n = len(pts)
        best, a, b = 0.0, 0.0, 0.0
        for k in range(1, n - 1):        # the plane of nearness over the picture
            xb, yb, qb = pts[k]
            xc, yc, qc = pts[k + 1]
            det = (xb - xa) * (yc - ya) - (xc - xa) * (yb - ya)
            if abs(det) > abs(best):
                best = det
                a = ((qb - qa) * (yc - ya) - (qc - qa) * (yb - ya)) / det
                b = ((xb - xa) * (qc - qa) - (xc - xa) * (qb - qa)) / det
        if abs(best) < 1e-9:
            return
        edges = [(pts[k], pts[(k + 1) % n]) for k in range(n)]
        qb_, cb, ib = self.q, self.c, self.i
        for y in range(y0, y1 + 1):
            yc = y + 0.5
            lo, hi = 1e18, -1e18
            for p, r in edges:
                if (p[1] <= yc < r[1]) or (r[1] <= yc < p[1]):
                    x = p[0] + (yc - p[1]) * (r[0] - p[0]) / (r[1] - p[1])
                    if x < lo: lo = x
                    if x > hi: hi = x
            if lo > hi:
                continue
            xs = max(0, int(math.ceil(lo - 0.5)))
            xe = min(w - 1, int(math.floor(hi - 0.5)))
            if xs > xe:
                continue
            q = qa + a * (xs + 0.5 - xa) + b * (yc - ya)
            for i in range(y * w + xs, y * w + xe + 1):
                if q > qb_[i]:
                    qb_[i] = q
                    cb[i] = col
                    ib[i] = oid
                q += a

    def outline(self, far_q=None):
        """A dark line where one thing ends and another begins."""
        w, h, c, ids, q = self.w, self.h, self.c, self.i, self.q
        for y in range(h - 1):
            row = y * w
            for i in range(row, row + w - 1):
                k = ids[i]
                if k != ids[i + 1] or k != ids[i + w]:
                    if far_q is not None and max(q[i], q[i + 1], q[i + w]) < far_q:
                        continue
                    v = c[i]
                    c[i] = (((v >> 16) & 255) * 2 // 5 << 16) | (((v >> 8) & 255) * 2 // 5 << 8) | ((v & 255) * 2 // 5)

    def png(self, path):
        w, h, c = self.w, self.h, self.c
        raw = bytearray()
        for y in range(h):
            raw.append(0)
            raw += b''.join(v.to_bytes(3, 'big') for v in c[y * w:(y + 1) * w])
        def chunk(tag, data):
            return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag + data) & 0xffffffff)
        with open(path, 'wb') as f:
            f.write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0))
                    + chunk(b'IDAT', zlib.compress(bytes(raw), 6)) + chunk(b'IEND', b''))

def pack(c):
    return (int(max(0.0, min(1.0, c[0])) * 255 + 0.5) << 16) | (int(max(0.0, min(1.0, c[1])) * 255 + 0.5) << 8) | int(max(0.0, min(1.0, c[2])) * 255 + 0.5)

def paint(scene, view, bg=PAPER, fog=None, fog_dist=70.0):
    """The picture of a scene. `fog` is the colour things fade to with distance (seat views)."""
    cv = Canvas(view.w, view.h, pack(fog or bg))
    gids = {}
    for n, s in enumerate(scene):
        oid = gids.setdefault(s.gid, len(gids) + 1) if s.gid is not None else -(n + 1)
        for f in s.faces:
            nrm = (0.0, 0.0, 0.0)
            for k in range(len(f)):      # Newell's normal, steady for any convex ring
                p, r = f[k], f[(k + 1) % len(f)]
                nrm = add(nrm, ((p[1] - r[1]) * (p[2] + r[2]), (p[2] - r[2]) * (p[0] + r[0]), (p[0] - r[0]) * (p[1] + r[1])))
            nrm = norm(nrm)
            cen = mul((sum(p[0] for p in f), sum(p[1] for p in f), sum(p[2] for p in f)), 1.0 / len(f))
            if dot(nrm, view.view_dir(cen)) < 0:
                nrm = mul(nrm, -1.0)
            lum = AMBIENT + (1.0 - AMBIENT) * max(0.0, dot(nrm, LIGHT))
            col = tint(s.color, lum * 1.25) if s.color is not RED else s.color
            if fog:
                t = 1.0 - math.exp(-view.dist(cen) / fog_dist)
                col = (col[0] + (fog[0] - col[0]) * t, col[1] + (fog[1] - col[1]) * t, col[2] + (fog[2] - col[2]) * t)
            pts = view.poly(f)
            if pts:
                cv.fill(pts, pack(col), oid)
    cv.outline(far_q=1.0 / 45.0 if isinstance(view, Persp) else None)
    return cv

# ---------------------------------------------------------------- the page
class Fig:
    """One picture with lines and words drawn over it (in the picture's own pixels)."""
    def __init__(self, name, view, caption):
        self.name, self.view, self.caption, self.over = name, view, caption, []
        self.proof = []      # the same lines and the words' places, for the proof picture

    def line(self, a, b, cls='dim'):
        (x0, y0), (x1, y1) = a, b
        self.proof.append((x0, y0, x1, y1))
        self.over.append(f'<line class="{cls}" x1="{x0:.1f}" y1="{y0:.1f}" x2="{x1:.1f}" y2="{y1:.1f}"/>')

    def text(self, at, words, cls='lab', anchor='middle'):
        half = len(re.sub('<[^>]*>', '', words)) * 4.2      # about how wide the words are
        x0 = at[0] - (half if anchor == 'middle' else 0)
        self.proof.append((x0, at[1], x0 + 2 * half, at[1]))
        self.proof.append((x0, at[1] - 14, x0 + 2 * half, at[1] - 14))
        self.over.append(f'<text class="{cls}" x="{at[0]:.1f}" y="{at[1]:.1f}" text-anchor="{anchor}">{words}</text>')

    def ring(self, pts, cls='ghost'):
        d = ' '.join(f'{x:.1f},{y:.1f}' for x, y in pts)
        for k in range(len(pts)):
            self.proof.append(pts[k] + pts[(k + 1) % len(pts)])
        self.over.append(f'<polygon class="{cls}" points="{d}"/>')

    def measure(self, p, q, words, off=(0, -10)):
        """A dimension line between two points of the scene."""
        a, b = self.view.pt(p), self.view.pt(q)
        self.line(a, b, 'dim')
        for e in (a, b):
            self.over.append(f'<circle class="dot" cx="{e[0]:.1f}" cy="{e[1]:.1f}" r="3"/>')
        self.text(((a[0] + b[0]) / 2 + off[0], (a[1] + b[1]) / 2 + off[1]), words)

    def ruler(self, up=(0, 1, 0)):
        """Heights over the rails up the left edge of a flat view, and a one metre bar."""
        v = self.view
        if up == v.v:
            k = math.ceil(v.o[1])
            while k < v.o[1] + v.h / v.ppm:
                y = v.h - (k - v.o[1]) * v.ppm
                self.line((0, y), (14, y), 'tick')
                if y > 20:
                    self.text((18, y + 5), 'top of the rails' if k == 0 else f'{k} m', 'tickl', 'start')
                k += 1
        x1, y = v.w - 24, v.h - 22
        self.line((x1 - v.ppm, y), (x1, y), 'bar')
        self.line((x1 - v.ppm, y - 7), (x1 - v.ppm, y + 7), 'bar')
        self.line((x1, y - 7), (x1, y + 7), 'bar')
        self.text((x1 - v.ppm / 2, y - 9), '1 m', 'barl')

    def html(self, out, scene, show_w=None, **kw):
        cv = paint(scene, self.view, **kw)
        cv.png(os.path.join(out, self.name + '.png'))
        if PROOF:
            for x0, y0, x1, y1 in self.proof:
                n = int(max(abs(x1 - x0), abs(y1 - y0))) + 1
                for k in range(n + 1):
                    x, y = int(x0 + (x1 - x0) * k / n), int(y0 + (y1 - y0) * k / n)
                    if 0 <= x < cv.w and 0 <= y < cv.h:
                        cv.c[y * cv.w + x] = 0x1f5f99
            cv.png(os.path.join(out, 'proof-' + self.name + '.png'))
        w, h = self.view.w, self.view.h
        style = f' style="max-width:{show_w}px"' if show_w else ''
        return (f'<figure{style}><div class="pic"><img src="{self.name}.png" width="{w}" height="{h}" alt="{self.caption}">'
                f'<svg viewBox="0 0 {w} {h}" aria-hidden="true">{"".join(self.over)}</svg></div>'
                f'<figcaption>{self.caption}</figcaption></figure>')

PAGE = '''<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Obstacles: sketches to scale</title>
<style>
:root{--bg:#f3f1ec;--ink:#26241f;--soft:#6d685d;--card:#fffdf8;--line:#d9d4c7;--mark:#b3261e;--blue:#1f5f99}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.5 "Segoe UI",system-ui,sans-serif}
main{max-width:1400px;margin:0 auto;padding:28px 24px 60px}h1{font-size:28px;margin:0 0 6px;text-wrap:balance}
h2{font-size:22px;margin:40px 0 6px}h3{font-size:17px;margin:22px 0 4px}
p,li{max-width:76ch}p{margin:0 0 10px}.soft{color:var(--soft)}blockquote{margin:6px 0 10px;padding:2px 0 2px 14px;border-left:3px solid var(--line);font-style:italic;max-width:76ch}
.row{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;margin:12px 0}
figure{margin:0;background:var(--card);border:1px solid var(--line);border-radius:8px;overflow:hidden;flex:1 1 420px;min-width:0}
.pic{position:relative;line-height:0}.pic img{display:block;width:100%;height:auto}.pic svg{position:absolute;inset:0;width:100%;height:100%}
figcaption{padding:8px 14px;border-top:1px solid var(--line);font-size:15px}
.dim{stroke:var(--blue);stroke-width:2}.dot{fill:var(--blue)}.lab{fill:var(--blue);font:600 17px "Segoe UI",system-ui,sans-serif;paint-order:stroke;stroke:#fffdf8;stroke-width:4px}
.tick{stroke:#26241f;stroke-width:1.5}.bar{stroke:#fffdf8;stroke-width:3;paint-order:stroke}.barl{fill:#fffdf8;font:600 15px "Segoe UI",system-ui,sans-serif;paint-order:stroke;stroke:#26241f;stroke-width:3px}.tickl{fill:#26241f;font:13px "Segoe UI",system-ui,sans-serif;paint-order:stroke;stroke:#f3f1ec;stroke-width:3px}
.ghost{fill:none;stroke:var(--blue);stroke-width:2.5;stroke-dasharray:9 6}.ghost2{fill:none;stroke:var(--blue);stroke-width:2;stroke-dasharray:3 5}
.hit{fill:rgba(179,38,30,.22);stroke:var(--mark);stroke-width:2.5}.clear{fill:rgba(40,120,60,.16);stroke:#28783c;stroke-width:2.5}
.note{fill:#26241f;font:15px "Segoe UI",system-ui,sans-serif;paint-order:stroke;stroke:#fffdf8;stroke-width:4px}
.ask{background:#fff6d8;border:1px solid #e3cf87;border-radius:8px;padding:10px 14px;max-width:76ch;margin:10px 0}
</style><main>
__BODY__
</main></html>'''

# ---------------------------------------------------------------- the figures
def base(out, only):
    """The cart, the track and the lanes with nothing new in the way."""
    parts = []
    def want(name): return not only or name in only

    row = []
    if want('base-side'):
        v = side_view(-2.6, 4.4, -0.9, 2.3, ppm=160)
        f = Fig('base-side', v, 'The cart on a track with a gravel bed, from the left side. It travels to the right.')
        f.ruler()
        f.measure((0, 1.22, -0.72), (0, 1.22, 0.72), '1.44 m over the rim', off=(0, -10))
        f.measure((0, -0.02, 2.5), (0, 1.10, 2.5), '1.10 m', off=(44, 6))
        f.measure((0, -0.32, 1.2), (0, -0.32, 1.8), 'a tie every 0.6 m', off=(0, 26))
        scene = floor(-3, 3, -4, 6) + track(0, -4, 6) + cart()
        row.append(f.html(out, scene, show_w=1120))
    if want('base-front'):
        v = front_view(-4.2, 4.2, -1.5, 4.8, ppm=110)
        f = Fig('base-front', v, 'From behind, looking along a single track in a timbered tunnel. Solid: at rest. '
                'Long dashes: up on two wheels at 25 degrees, the lean the game asks for at a beam or a rock spur today. '
                'Short dashes: 40 degrees, the room it leaves for wobble.')
        f.ruler()
        for phi, cls in ((PHI_DODGE, 'ghost'), (PHI_DODGE + PHI_WOBBLE, 'ghost2')):
            for ring in cart_section(phi):
                f.ring([v.pt((x, y, 0)) for x, y in ring], cls)
        f.ring([v.pt((TIMBER_RADIUS * math.cos(a), TUBE_AXIS + TIMBER_RADIUS * math.sin(a), 0))
                for a in [math.radians(t) for t in range(-21, 202, 3)]], 'ghost2')
        f.text(v.pt((-4.0, 4.45, 0)), 'the rock is cut about this far back', 'note', 'start')
        f.measure((-0.45, -0.34, 0), (0.45, -0.34, 0), '0.90 m between the rails', off=(0, 24))
        f.measure((-0.5, 1.28, 0), (0.5, 1.28, 0), '1.00 m wide', off=(0, -10))
        scene = [s for s in tunnel(-1, 13, with_walls=False)] + cart()
        row.append(f.html(out, scene, show_w=924))
    if row:
        parts.append('<h2>The cart and its track</h2><p>Everything on this page is drawn to these sizes, which are the game\'s own.</p>'
                     '<div class="row">' + ''.join(row) + '</div>')

    row = []
    if want('lanes-seat'):
        f = Fig('lanes-seat', seat_view(0.0, 0.0), 'Three lanes from the seat, in the middle lane. The right lane is closed 25 m ahead '
                'by the buffer stop with its red lantern: the only thing that stands in a lane today.')
        scene = lanes(-12, 90) + cart() + buffer_stop(LANES_APART, 25.0)
        row.append(f.html(out, scene, fog=FOG, fog_dist=75.0))
    if want('lanes-front'):
        v = front_view(-5.9, 5.9, -1.3, 4.4, ppm=95)
        f = Fig('lanes-front', v, 'The same from behind, flat. Tracks 2.7 m apart, one timber set over all three, its cap 3.45 m over the rails.')
        f.ruler()
        f.measure((0, 1.5, 0), (LANES_APART, 1.5, 0), '2.7 m', off=(0, -10))
        scene = [s for s in lanes(-1, 13, with_walls=False)] + cart() + buffer_stop(LANES_APART, 6.0)
        row.append(f.html(out, scene))
    if row:
        parts.append('<h2>The three lanes</h2><div class="row">' + ''.join(row) + '</div>')
    return ''.join(parts)

SIZES = [('cart', 'About the cart\'s size', 1.5, 1.0), ('mid', 'Half as big again', 2.1, 1.6), ('lane', 'As big as a lane takes', 2.6, 2.3)]
SEED = 2

def close_view(zb=0.0, x=0.0, w=960, h=640):
    """From the left of the track, a little above, looking at a thing at zb with the cart
    waiting before it."""
    return Persp((x - 5.2, 2.5, zb - 7.0), (x + 0.2, 0.45, zb - 2.2), 46.0, w, h)

def one_track_scene(kw, extra, cart_z=-4.6, z0=-9.0, z1=9.0):
    return floor(-5, 5, z0, z1) + track(0, z0, z1, **kw) + extra + cart(z=cart_z)

def lanes_scene(kw, extra, lane=2, z1=90.0):
    return lanes(-12, z1, own={lane: kw}) + extra + cart()

def boulder_figs(out, only):
    def want(name): return not only or name in only
    parts = ['<h2>The boulder</h2><blockquote>A boulder, which is randomized based on the seed, and made to look just like the '
             'rocks and caves in the game... it lies in the middle of the track... it tells a story of a large boulder falling hard '
             'right on the two rails, would be great if it was enough to mangle those two rails.</blockquote>'
             '<p>The boulders here are made the way the game makes its walls: a lump of rock cut into the same triangle facets, '
             'so every seed gives another one. Your words leave three things open, and the sketches differ there: how large it is, '
             'what it did to the rails, and how fine its facets are.</p>']
    # ---- how large
    row, notes = [], []
    if want('boulder-sizes'):
        v = side_view(-3.2, 22.0, -1.1, 3.1, ppm=56)
        f = Fig('boulder-sizes', v, 'The three sizes from the side, with the cart before the first. Heights are over the top of the rails.')
        f.ruler()
        scene, cuts, skips = floor(-3, 3, -5, 24), {-1: [], 1: []}, []
        for n, (key, name, across, high) in enumerate(SIZES):
            kw, extra, _ = boulder_track(SEED, across, high, 'snapped', zb=4.0 + 7.0 * n)
            scene += extra
            skips.append(kw['skip'])
            for sd in (-1, 1):
                cuts[sd] += kw['cut'][sd]
            f.text(v.pt((0, 2.75, 4.0 + 7.0 * n)), f'{across} m across, {high} m high', 'note')
        scene += track(0, -5, 24, skip=lambda z: any(sk(z) for sk in skips), cut=cuts) + cart(z=-1.2)
        row.append(f.html(out, scene))
    parts.append('<h3>How large, beside the cart?</h3><p>The lanes are 2.7 m apart, so a boulder much over 2.6 m across would '
                 'reach the cart in the next lane. That is the largest drawn.</p><div class="row">' + ''.join(row) + '</div>')
    row = []
    for key, name, across, high in SIZES:
        kw, extra, outline = boulder_track(SEED, across, high, 'snapped')
        rest, lean = beside(hull(outline))
        if want('boulder-' + key):
            f = Fig('boulder-' + key, close_view(), f'<b>{name}</b>: {across} m across, {high} m over the rails. A cart in the next lane '
                    f'passes it with {rest:.1f} m to spare, and with {lean:.1f} m when it is up on two wheels leaning toward it.')
            row.append(f.html(out, one_track_scene(kw, extra)))
    parts.append('<div class="row">' + ''.join(row) + '</div>')
    row = []
    for key, name, across, high in SIZES:
        if want('boulder-' + key + '-seat'):
            kw, extra, _ = boulder_track(SEED, across, high, 'snapped', x=LANES_APART, zb=25.0)
            f = Fig('boulder-' + key + '-seat', seat_view(zoom=2.0), f'{name}, in the right lane, from the seat 25 m before it (a little over a second at 20 m/s). The middle of the screen, enlarged twice.')
            row.append(f.html(out, lanes_scene(kw, extra), fog=FOG, fog_dist=75.0))
    parts.append('<div class="row">' + ''.join(row) + '</div>')
    # ---- the rails
    row = []
    for key, name, words in (('pressed', 'Driven into the bed', 'The rails go down under the rock on both sides and stay whole.'),
                             ('snapped', 'Snapped, the ends sprung up', 'Both rails broke short of the rock; the ends stand up and lean outward.'),
                             ('torn', 'One torn off and thrown aside', 'One rail is ripped off its ties and lies beside the track; the other is humped and goes under the rock.')):
        if want('rails-' + key):
            kw, extra, _ = boulder_track(SEED, 2.1, 1.6, key)
            f = Fig('rails-' + key, close_view(), f'<b>{name}.</b> {words}')
            row.append(f.html(out, one_track_scene(kw, extra)))
    parts.append('<h3>What it did to the two rails</h3><p>Nobody rides past here, so the steel may stand up as far as you like. '
                 'In all three a tie is snapped and the ones beside it are knocked askew.</p><div class="row">' + ''.join(row) + '</div>')
    # ---- seeds and facets
    row = []
    for key, cell, words in (('walls', 0.8, 'Facets as large as the walls\' own (the game cuts its rock every 0.8 m)'),
                             ('fine', 0.5, 'Finer facets (every 0.5 m): more shape, but not the grain of the walls beside it')):
        if want('seeds-' + key):
            scene = floor(-3, 16, -6, 6)
            for n, seed in enumerate((1, 2, 3, 4)):
                scene += boulder(seed, 2.1, 1.6, x=1.0 + 3.6 * n, z=0.0, cell=cell)[0]
            scene += cart(x=-1.9, z=0.0)
            f = Fig('seeds-' + key, Persp((6.0, 3.0, -9.5), (5.6, 0.3, 0.0), 52.0, 1400, 520), words + '. Four seeds, each 2.1 m across.')
            row.append(f.html(out, scene))
    parts.append('<h3>Another one for every seed, and how fine its facets are</h3><div class="row">' + ''.join(row) + '</div>')
    # ---- what stands before it
    row = []
    for key, words, stop in (('bare', 'Nothing before it: the boulder is its own warning.', False),
                             ('stop', 'A buffer stop with the red lantern 5 m before it: the warning you have ridden.', True)):
        if want('before-' + key):
            kw, extra, _ = boulder_track(SEED, 2.1, 1.6, 'snapped', x=LANES_APART, zb=30.0)
            if stop:
                extra = extra + buffer_stop(LANES_APART, 30.0 - 1.3 - 5.0)
            f = Fig('before-' + key, seat_view(zoom=2.0), words + ' From the seat, 30 m before the boulder (a second and a half at 20 m/s); the middle of the screen, enlarged twice.')
            row.append(f.html(out, lanes_scene(kw, extra), fog=FOG, fog_dist=75.0))
    parts.append('<h3>What stands before it</h3><blockquote>A buffer stop is a "warning sign" for something directly ahead of you that '
                 'you can\'t pass such as a boulder and/or damaged track or just the end of a line.</blockquote>'
                 '<p>Only the stop is drawn, since the other kinds of sign are yours to describe.</p><div class="row">' + ''.join(row) + '</div>')
    return ''.join(parts)

def gap_figs(out, only):
    def want(name): return not only or name in only
    parts = ['<h2>Where one rail is missing: the mangled ends</h2><blockquote>The gaps in the rails are okay but I\'d like to see the '
             'mangled bits of rail (maybe bent and/or broken off to the side).</blockquote>'
             '<p>The gap is 8 m here; the cart comes up on two wheels on the rail that is left. Your words leave open which way the steel '
             'went, so the three differ there. In each one the ties inside the gap are broken off short, as they are cut off today.</p>']
    row = []
    for key, name, words in (('down', 'Bent down', 'The last metre and a half of rail hangs down into the bed, at both ends.'),
                             ('side', 'Curled off to the side', 'Both ends are curled outward, away from the track, lying nearly flat.'),
                             ('off', 'Broken off, the piece beside the track', 'Short kinked stubs at both ends; the length that broke out lies on the bed beside the track.')):
        kw, extra, pts = gap_track(key)
        ok = lifted_clear(pts, -1)
        if want('gap-' + key):
            f = Fig('gap-' + key, Persp((-4.6, 3.3, -7.6), (0.1, -0.1, 2.2), 50.0, 1100, 640),
                    f'<b>{name}.</b> {words} ' + ('The lifted wheels pass clear of the steel at every lean the game allows here.' if ok else
                                                  '<b>The lifted wheels would touch the steel at some lean: not buildable as drawn.</b>'))
            scene = floor(-14, 6, -9, 30) + track(0, -9, 30, **kw) + extra + cart(z=-3.0, phi_deg=GAP_PHI)
            row.append(f.html(out, scene))
        if want('gap-' + key + '-end'):
            f = Fig('gap-' + key + '-end', Persp((-2.9, 1.5, -3.4), (-0.3, -0.1, 0.4), 50.0, 800, 640), f'{name}: the end where the rail stops, close.')
            scene = floor(-14, 6, -9, 30) + track(0, -9, 30, **kw) + extra
            row.append(f.html(out, scene, show_w=520))
    parts.append('<div class="row">' + ''.join(row) + '</div>')
    return ''.join(parts)

def rocks_figs(out, only):
    def want(name): return not only or name in only
    parts = ['<h2>Rocks that fell on one side (today\'s low rock)</h2><blockquote>it should look like rocks fell on the track one way or '
             'another</blockquote><p>The move stays: you lean away, the wheels on that side lift and fly over. That only works if what '
             'lies over the rail is low, about 0.25 m, and anything taller lies outside the wheels. Each sketch is tested against the '
             'cart at rest (it must hit) and up on two wheels at 25 and at 40 degrees (it must not). They differ in the story: '
             'where the rocks came from.</p>']
    row = []
    for key, name, words in (('slide', 'A slide from the wall', 'A tongue of rubble that came off the wall: large at the back, small and low where it reaches over the rail. Only at a wall.'),
                             ('loose', 'A handful from the roof', 'Loose lumps on and beside one rail, nothing from the wall, so it could lie in any lane.'),
                             ('slab', 'One slab', 'A single flat slab that came down and lies across one rail.')):
        rocks, rings = fallen_rocks(key)
        rest = any(convex_hit(r, c) for r in rings for c in cart_section(0.0))
        clear = all(not convex_hit(r, c) for r in rings for phi in (PHI_DODGE, PHI_DODGE + PHI_WOBBLE) for c in cart_section(phi))
        verdict = ('Tested: the cart at rest hits it, and on two wheels it clears it.' if rest and clear else
                   '<b>Tested and not right yet:</b> ' + ('the cart at rest would miss it; ' if not rest else '') + ('on two wheels it would still touch.' if not clear else ''))
        wall = walls(3.3, -9, 12, top=2.6, roof=False, sides=(-1,)) if key == 'slide' else []
        if want('rocks-' + key):
            f = Fig('rocks-' + key, Persp((-1.9, 2.5, -5.6), (-0.9, 0.1, 1.6), 50.0, 960, 640), f'<b>{name}.</b> {words} {verdict}')
            scene = floor(-9, 5, -9, 12) + track(0, -9, 12) + wall + rocks + cart(z=-1.9, phi_deg=PHI_DODGE)
            row.append(f.html(out, scene))
        if want('rocks-' + key + '-front'):
            v = front_view(-3.9, 1.9, -0.9, 2.3, ppm=150)
            f = Fig('rocks-' + key + '-front', v, f'{name}, from behind. Solid: the cart at rest. Dashes: on two wheels at 25 and at 40 degrees.')
            f.ruler()
            for phi, cls in ((PHI_DODGE, 'ghost'), (PHI_DODGE + PHI_WOBBLE, 'ghost2')):
                for ring in cart_section(phi):
                    f.ring([v.pt((x, y, 0)) for x, y in ring], cls)
            scene = floor(-9, 5, -1, 6) + track(0, -1, 6) + [w for w in wall if max(q[2] for q in w.faces[0]) > 4.4] + rocks + cart(z=-0.6)
            row.append(f.html(out, scene, show_w=600))
    parts.append('<div class="row">' + ''.join(row) + '</div>')
    return ''.join(parts)

def trestle_figs(out, only):
    def want(name): return not only or name in only
    parts = ['<h2>A gap on timber: the damage underneath</h2><blockquote>When these gaps occur on top of some timbers it would be '
             'great if we could make those timbers (like a trestle) look damaged along with the rail.</blockquote><blockquote>like a big '
             'monster took a bite out of the whole track/frame assembly</blockquote>'
             '<p>A trestle 4 m over the ground, the same 8 m gap, the rail ends hanging down. The rail you ride and everything under '
             'it stays whole. The three differ in how much of the timber went with the rail.</p>']
    row = []
    for key, name, words in (('stringer', 'The beam under the rail went too', 'The long beam under the missing rail is broken out and the ties are snapped short. The frames stand whole.'),
                             ('bent', 'The frames lost their side', 'As before, and the two frames under the gap lost their cap end and the top of their post; a brace hangs broken.'),
                             ('bite', 'Bitten', 'The same damage, but the broken edge of the ties runs in four round bites, as if by teeth.')):
        scene, pts = trestle_gap(key)
        ok = lifted_clear(pts, -1)
        if want('trestle-' + key):
            f = Fig('trestle-' + key, Persp((-8.8, 1.1, -7.0), (0.3, -1.6, 2.8), 54.0, 1100, 700),
                    f'<b>{name}.</b> {words}' + ('' if ok else ' <b>The lifted wheels would touch the steel: not buildable as drawn.</b>'))
            row.append(f.html(out, scene + cart(z=-2.6, phi_deg=GAP_PHI)))
        if want('trestle-' + key + '-top'):
            v = top_view(-3.0, 11.0, -2.0, 2.0, ppm=64)
            f = Fig('trestle-' + key + '-top', v, f'{name}, from above. The cart travels to the right; the missing rail is the upper one.')
            row.append(f.html(out, scene, show_w=896))
    parts.append('<div class="row">' + ''.join(row) + '</div>')
    return ''.join(parts)

FOG = (0.20, 0.19, 0.18)

PROOF = False   # --proof: also write proof-<name>.png with the drawn-over lines plotted in

def main():
    global PROOF
    args = [a for a in sys.argv[1:] if a != '--proof']
    PROOF = '--proof' in sys.argv
    out = args[0] if args else os.path.join('screenshots', 'obstacles')
    only = set(args[1:])
    os.makedirs(out, exist_ok=True)
    body = ('<h1>Obstacles: sketches to scale</h1>'
            '<p>Your obstacles get drawn here before anything is built in the game: each one two or three ways, beside the cart, '
            'from the side and from the seat. Nothing on this page is in the game.</p>'
            '<p class="soft">The pictures are lit like a workshop so shapes are easy to read. The mine is darker.</p>'
            '<p>On this page: the boulder; the mangled rail ends where one rail is missing; the damaged timber under such a gap; '
            'the rocks that fell on one side; and at the end the bare cart, track and lanes everything is measured against.</p>')
    body += boulder_figs(out, only)
    body += gap_figs(out, only)
    body += trestle_figs(out, only)
    body += rocks_figs(out, only)
    body += base(out, only)
    if not only:
        with open(os.path.join(out, 'index.html'), 'w', encoding='utf-8') as f:
            f.write(PAGE.replace('__BODY__', body))
    print('wrote', out)

if __name__ == '__main__':
    main()
