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
TIMBERC = (0.46, 0.34, 0.22)    # posts, caps, ties, beams
TIMBER_END = (0.62, 0.50, 0.35)
STONE = (0.40, 0.38, 0.35)
GRAVEL = (0.47, 0.45, 0.42)
DIRT = (0.36, 0.31, 0.26)
STEEL = (0.33, 0.33, 0.36)
RAIL = (0.42, 0.40, 0.40)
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
def track(x=0.0, z0=-10.0, z1=60.0, bed=True, gid_rails=None, skip=None):
    """One track: rails, ties, and the gravel bed. `skip(z)` true leaves a tie out."""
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
            w = TIE_HALF_WIDTH + 0.04 * jit('tw', x, k)
            out.append(box(x - w, x + w, -RAIL_HEIGHT - TIE_THICKNESS, -RAIL_HEIGHT, z - TIE_HALF_LEN, z + TIE_HALF_LEN,
                           tint(TIMBERC, 1.0 + 0.10 * jit('tie', x, k))))
        k += 1
    for side in (-1, 1):
        out += rail(x + side * GAUGE_HALF, z0, z1, gid=gid_rails or ('rail', x, side))
    return out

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

def walls(x_half, z0, z1, top=4.3, roof=True):
    """Rock beside and over a hall, in rough panels. Left out of side views."""
    out = []
    z = z0
    while z < z1:
        zb = min(z1, z + 2.0)
        for side in (-1, 1):
            lean = 0.25 * jit('wall', side, round(z, 2))
            out.append(Solid([[(side * x_half, FLOOR, z), (side * x_half, FLOOR, zb),
                               (side * (x_half + lean * 0.3), top, zb), (side * (x_half + lean * 0.3), top, z)]],
                             tint(STONE, 0.9 + 0.08 * jit('wallc', side, round(z, 2))), gid='rock'))
        if roof:
            out.append(Solid([[(-x_half - 0.3, top, z), (x_half + 0.3, top, z), (x_half + 0.3, top, zb), (-x_half - 0.3, top, zb)]],
                             tint(STONE, 0.72 + 0.06 * jit('roof', round(z, 2))), gid='rock'))
        z = zb
    return out

def timber_set(z, x_lo, x_hi):
    """One set: a post each side and a cap over them. x_lo, x_hi are the posts' middles."""
    h = TIMBER / 2
    t = tint(TIMBERC, 1.0 + 0.08 * jit('set', round(z, 2)))
    cap_lo = SET_CAP_Y - h
    return [box(x_lo - h, x_lo + h, FLOOR - 0.1, cap_lo, z - h, z + h, t),
            box(x_hi - h, x_hi + h, FLOOR - 0.1, cap_lo, z - h, z + h, t),
            box(x_lo - h - 0.15, x_hi + h + 0.15, cap_lo, cap_lo + TIMBER, z - h, z + h, tint(t, 1.05))]

def lanes(z0=-10.0, z1=70.0, n=3, with_walls=True, skip=None):
    """The three lanes as ridden in yard-1: tracks 2.7 m apart under one row of sets."""
    xs = [LANES_APART * (i - (n - 1) / 2) for i in range(n)]
    out = floor(xs[0] - FRAME_POST_X - 1.0, xs[-1] + FRAME_POST_X + 1.0, z0, z1)
    for x in xs:
        out += track(x, z0, z1, skip=(lambda z, x=x: skip(x, z)) if skip else None)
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

def seat_view(cart_z=0.0, lane_x=0.0, w=1280, h=720):
    """What the player sees: the chase camera behind and above the cart, looking down the
    track. The game widens its view with speed (62 to 84 degrees); this is about 20 m/s."""
    return Persp((lane_x, ARM_UP, cart_z - ARM_BACK), (lane_x, 0.6, cart_z + 14.0), 74.0, w, h)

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
        row.append(f.html(out, scene, fog=(0.20, 0.19, 0.18), fog_dist=75.0))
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
            'from the side and from the seat. So far the page holds only what the sketches will stand on.</p>'
            '<p class="soft">The pictures are lit like a workshop so shapes are easy to read. The mine is darker.</p>')
    body += base(out, only)
    if not only:
        with open(os.path.join(out, 'index.html'), 'w', encoding='utf-8') as f:
            f.write(PAGE.replace('__BODY__', body))
    print('wrote', out)

if __name__ == '__main__':
    main()
