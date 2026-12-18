"""Draw the website's desktop wallpaper: site/wallpaper.svg.

A tiny flat-shaded renderer in plain Python (no numpy): a faceted heightfield of
hills, a track that forks at a switch, one branch over a trestle, both into
tunnels with timber sets, and a cart with its lamp. Colours follow the game
(rock, dirt, ballast, ties, steel, lamp light, sky, fog). Drawn back to front
(painter's algorithm) over a camera-centred polar grid, so every facet is about
the same size on screen.

    python scripts/site_wallpaper.py            # writes site/wallpaper.svg
"""

import bisect
import math
import os
import random

W, H = 1920, 1080
HFOV = math.radians(50.0)
FOCAL = (W / 2) / math.tan(HFOV / 2)
CAM = (6.0, 11.0, -22.0)
PITCH = math.radians(7.0)  # looking down
SUN = (-0.45, 0.78, -0.42)  # toward the light
FOG = (0.70, 0.80, 0.91)
FOG_DIST = 800.0

# The game's colours (sRGB 0..1), from density.rs, cart_model.rs, lighting.rs, the screenshot.
ROCK = (0.46, 0.44, 0.41)
DIRT = (0.42, 0.35, 0.27)
GRASS = (0.42, 0.58, 0.26)
GRASS_DRY = (0.55, 0.60, 0.30)
BALLAST = (0.36, 0.39, 0.47)
TIE = (0.50, 0.30, 0.18)
TIMBER = (0.55, 0.36, 0.22)
STEEL = (0.62, 0.63, 0.70)
LAMP = (1.0, 0.82, 0.55)
CART = (0.40, 0.41, 0.46)

rng = random.Random(18)  # seed 18, the site's screenshot seed


def norm(v):
    m = math.sqrt(v[0] ** 2 + v[1] ** 2 + v[2] ** 2) or 1.0
    return (v[0] / m, v[1] / m, v[2] / m)


SUN = norm(SUN)


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def smooth(e0, e1, x):
    t = max(0.0, min(1.0, (x - e0) / (e1 - e0)))
    return t * t * (3 - 2 * t)


def project(p):
    d = sub(p, CAM)
    cp, sp = math.cos(PITCH), math.sin(PITCH)
    zc = d[2] * cp - d[1] * sp
    yc = d[1] * cp + d[2] * sp
    if zc < 0.5:
        return None
    return (W / 2 + FOCAL * d[0] / zc, H / 2 - FOCAL * yc / zc, zc)


# ---------------------------------------------------------------- noise


def hash2(i, j, s=0):
    h = (i * 374761393 + j * 668265263 + s * 2147483647) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFF) / 65535.0


def vnoise(x, z, s=0):
    i, j = math.floor(x), math.floor(z)
    fx, fz = x - i, z - j
    ux, uz = fx * fx * (3 - 2 * fx), fz * fz * (3 - 2 * fz)
    a, b = hash2(i, j, s), hash2(i + 1, j, s)
    c, d = hash2(i, j + 1, s), hash2(i + 1, j + 1, s)
    return (a + (b - a) * ux) * (1 - uz) + (c + (d - c) * ux) * uz


def fbm(x, z, s=0, octaves=4):
    v, amp, f = 0.0, 1.0, 1.0
    for o in range(octaves):
        v += amp * (vnoise(x * f, z * f, s + o) * 2 - 1)
        amp *= 0.5
        f *= 2.03
    return v


# ---------------------------------------------------------------- the tracks


def track_points(xf, yf, z0, z1, step=0.5):
    pts = []
    z = z0
    while z <= z1 + 1e-6:
        pts.append((xf(z), yf(z), z))
        z += step
    return pts


MAIN_PORTAL = 150.0
BRANCH_PORTAL = 185.0
SWITCH_Z = 34.0
GULLY_Z = 100.0


def main_x(z):
    return -40.0 * smooth(42.0, 140.0, z)


def main_y(z):
    return 0.4 + 1.6 * smooth(45.0, 145.0, z)


def branch_x(z):
    return 52.0 * smooth(SWITCH_Z, 165.0, z) ** 1.15


def branch_y(z):
    return 0.4 + 1.4 * smooth(SWITCH_Z, 85.0, z)


MAIN = track_points(main_x, main_y, -30.0, MAIN_PORTAL)
BRANCH = track_points(branch_x, branch_y, SWITCH_Z, BRANCH_PORTAL)
TRACKS = [(MAIN, MAIN_PORTAL), (BRANCH, BRANCH_PORTAL)]

# ---------------------------------------------------------------- terrain


def bump(x, z, cx, cz, rx, rz, h):
    d = ((x - cx) / rx) ** 2 + ((z - cz) / rz) ** 2
    return h * math.exp(-d * 1.6)


def natural_height(x, z):
    h = 1.0 * fbm(x * 0.025, z * 0.025, 1)
    h += bump(x, z, -52, MAIN_PORTAL + 38, 46, 40, 30)  # the main line's hill
    h += bump(x, z, -120, MAIN_PORTAL + 10, 50, 70, 22)
    h += bump(x, z, 70, BRANCH_PORTAL + 36, 52, 42, 34)  # the branch's hill
    h += bump(x, z, 140, BRANCH_PORTAL - 10, 50, 60, 20)
    h += bump(x, z, 10, 330, 110, 60, 34)  # between them, behind
    h += 70 * smooth(380, 700, z) * (0.6 + 0.4 * fbm(x * 0.006, z * 0.006, 7))  # the far range
    h += 55 * smooth(600, 900, z) * max(0.0, fbm(x * 0.004 + 3, 2, 9))
    h += bump(x, z, -150, 50, 70, 70, 14)  # the foreground rises
    h += bump(x, z, 170, 40, 80, 60, 10)
    # the gully under the trestle, running across the branch
    gx = branch_x(GULLY_Z)
    if x > 6:
        h -= 8.0 * math.exp(-((z - GULLY_Z - 0.1 * (x - gx)) / 10.0) ** 2) * smooth(6, 20, x)
    # rough facets
    h += 1.3 * fbm(x * 0.08, z * 0.08, 3) * smooth(40, 160, z + abs(x))
    return h


def nearest(track, x, z):
    best, bp = 1e18, None
    for p in track[::2]:
        d = (p[0] - x) ** 2 + (p[2] - z) ** 2
        if d < best:
            best, bp = d, p
    return math.sqrt(best), bp


def height(x, z):
    h = natural_height(x, z)
    for track, portal in TRACKS:
        if z > portal + 1.0 or z < track[0][2] - 4:
            continue
        d, p = nearest(track, x, z)
        if d > 40:
            continue
        ty = p[1] - 0.45
        # carve a cut: 2.4 m flat, then 1:0.8 walls
        cut = ty + max(0.0, d - 2.4) * 1.25
        h = min(h, cut)
        # fill an embankment, except over the gully (the trestle)
        if not (track is BRANCH and GULLY_Z - 22 < p[2] < GULLY_Z + 22):
            fill = ty - max(0.0, d - 2.4) * 0.6
            h = max(h, fill)
    return h


# ---------------------------------------------------------------- drawing list

polys = []  # (key, svg string); drawn in decreasing key


def mix(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))


def fogged(c, zc):
    f = 1.0 - math.exp(-max(0.0, zc) / FOG_DIST)
    return mix(c, FOG, f * 0.92)


def hexc(c):
    return "#%02x%02x%02x" % tuple(max(0, min(255, int(round(v * 255)))) for v in c)


def shade(base, n, amb=0.52, k=0.62):
    if n[1] < 0:
        n = (-n[0], -n[1], -n[2])
    lit = amb + k * max(0.0, dot(n, SUN))
    return tuple(v * lit for v in base)


def add_poly(key, pts3, color, extra=""):
    pr = [project(p) for p in pts3]
    if any(p is None for p in pr):
        return
    xs = [p[0] for p in pr]
    ys = [p[1] for p in pr]
    if max(xs) < -20 or min(xs) > W + 20 or max(ys) < -20 or min(ys) > H + 20:
        return
    zc = sum(p[2] for p in pr) / len(pr)
    c = hexc(fogged(color, zc))
    s = " ".join("%.1f,%.1f" % (p[0], p[1]) for p in pr)
    polys.append((key, '<polygon points="%s" fill="%s" stroke="%s"%s/>' % (s, c, c, extra)))


def face(key, pts3, base, jitter=0.0, amb=0.52, k=0.62):
    n = norm(cross(sub(pts3[1], pts3[0]), sub(pts3[2], pts3[0])))
    c = shade(base, n, amb, k)
    if jitter:
        j = 1.0 + (rng.random() * 2 - 1) * jitter
        c = tuple(v * j for v in c)
    add_poly(key, pts3, c)


def depth_key(p):
    return project(p)[2] if project(p) else -1


# terrain over a polar grid around the camera
angles = []
a = -50.0
while a <= 50.0:
    angles.append(math.radians(a))
    a += 1.35
rows = []
z = -6.0
while z < 1100:
    rows.append(z)
    z += 0.055 * (z + 32) + 0.25

grid = []
for ri, rz in enumerate(rows):
    row = []
    for ci, an in enumerate(angles):
        r = rz - CAM[2]
        x = math.tan(an) * r
        cell = 0.055 * (rz + 32)
        jx = (hash2(ri, ci, 11) - 0.5) * cell * 0.55
        jz = (hash2(ri, ci, 12) - 0.5) * cell * 0.45
        if 0 < ri < len(rows) - 1:
            x, zz = x + jx, rz + jz
        else:
            zz = rz
        row.append((x, height(x, zz), zz))
    grid.append(row)


def terrain_color(p0, p1, p2, n):
    ymid = (p0[1] + p1[1] + p2[1]) / 3
    zmid = (p0[2] + p1[2] + p2[2]) / 3
    xmid = (p0[0] + p1[0] + p2[0]) / 3
    up = abs(n[1])
    if up > 0.86:
        g = mix(GRASS, GRASS_DRY, vnoise(xmid * 0.04, zmid * 0.04, 5))
        return g
    if up > 0.74:
        return mix(DIRT, GRASS, (up - 0.74) / 0.12 * 0.6)
    band = math.floor(ymid / 2.6)
    k = 1.0 + 0.12 * (1 if band % 2 else -1) * 0.5
    return tuple(v * k for v in (ROCK if up < 0.62 else DIRT))


def cell_tris(ri, ci):
    a0, b0 = grid[ri][ci], grid[ri][ci + 1]
    a1, b1 = grid[ri + 1][ci], grid[ri + 1][ci + 1]
    return [(a0, a1, b1), (a0, b1, b0)] if (ri + ci) % 2 else [(a0, a1, b0), (b0, a1, b1)]


def mesh_height(x, z):
    """The drawn (faceted) ground under (x, z): trees stand on the facets, not the smooth field."""
    ri0 = max(0, min(len(rows) - 2, bisect.bisect_right(rows, z) - 1))
    an = math.atan2(x, z - CAM[2])
    ci0 = max(0, min(len(angles) - 2, bisect.bisect_right(angles, an) - 1))
    for ri in range(max(0, ri0 - 1), min(len(rows) - 1, ri0 + 2)):
        for ci in range(max(0, ci0 - 1), min(len(angles) - 1, ci0 + 2)):
            for p0, p1, p2 in cell_tris(ri, ci):
                d = (p1[2] - p2[2]) * (p0[0] - p2[0]) + (p2[0] - p1[0]) * (p0[2] - p2[2])
                if abs(d) < 1e-9:
                    continue
                w0 = ((p1[2] - p2[2]) * (x - p2[0]) + (p2[0] - p1[0]) * (z - p2[2])) / d
                w1 = ((p2[2] - p0[2]) * (x - p2[0]) + (p0[0] - p2[0]) * (z - p2[2])) / d
                w2 = 1 - w0 - w1
                if min(w0, w1, w2) >= -1e-6:
                    return w0 * p0[1] + w1 * p1[1] + w2 * p2[1], (p0, p1, p2)
    return height(x, z), None


for ri in range(len(rows) - 1):
    for ci in range(len(angles) - 1):
        a0, b0 = grid[ri][ci], grid[ri][ci + 1]
        a1, b1 = grid[ri + 1][ci], grid[ri + 1][ci + 1]
        tris = [(a0, a1, b1), (a0, b1, b0)] if (ri + ci) % 2 else [(a0, a1, b0), (b0, a1, b1)]
        for t in tris:
            n = norm(cross(sub(t[1], t[0]), sub(t[2], t[0])))
            base = terrain_color(*t, n)
            j = 1.0 + (hash2(ri * 2 + (t is tris[1]), ci, 21) * 2 - 1) * 0.06
            c = tuple(v * j for v in shade(base, n))
            key = max(depth_key(t[0]), depth_key(t[1]), depth_key(t[2]))
            add_poly(key, list(t), c)


# ---------------------------------------------------------------- track pieces


def frame(track, i):
    a = track[max(0, i - 1)]
    b = track[min(len(track) - 1, i + 1)]
    t = norm((b[0] - a[0], 0.0, b[2] - a[2]))
    side = (t[2], 0.0, -t[0])  # right
    return t, side


def off(p, side, s, dy=0.0, t=None, f=0.0):
    x = p[0] + side[0] * s + (t[0] * f if t else 0)
    z = p[2] + side[2] * s + (t[2] * f if t else 0)
    return (x, p[1] + dy, z)


def ground_at(x, z):
    return natural_height(x, z)


def on_trestle(track, p):
    return track is BRANCH and ground_at(p[0], p[2]) < p[1] - 1.6


def draw_track(track, portal, skip_before=None):
    n = len(track)
    for i in range(n - 1):
        p, q = track[i], track[i + 1]
        if p[2] > portal:
            break
        if skip_before is not None and p[2] < skip_before:
            continue
        t, s = frame(track, i)
        t2, s2 = frame(track, i + 1)
        key = depth_key(p) - 0.05
        tres = on_trestle(track, p)
        if not tres:
            # ballast: top and two shoulders to a foot 2.0 m out
            face(key, [off(p, s, -1.35, 0.05), off(q, s2, -1.35, 0.05), off(q, s2, 1.35, 0.05), off(p, s, 1.35, 0.05)], BALLAST, 0.05)
            face(key + 0.01, [off(p, s, -2.0, -0.45), off(q, s2, -2.0, -0.45), off(q, s2, -1.35, 0.05), off(p, s, -1.35, 0.05)], BALLAST, 0.05)
            face(key + 0.01, [off(p, s, 1.35, 0.05), off(q, s2, 1.35, 0.05), off(q, s2, 2.0, -0.45), off(p, s, 2.0, -0.45)], BALLAST, 0.05)
        else:
            # two stringers on the bents
            for sx in (-0.55, 0.55):
                face(key, [off(p, s, sx - 0.18, -0.05), off(q, s2, sx - 0.18, -0.05), off(q, s2, sx + 0.18, -0.05), off(p, s, sx + 0.18, -0.05)], TIMBER, 0.04)
                face(key, [off(p, s, sx - 0.18, -0.05), off(q, s2, sx - 0.18, -0.05), off(q, s2, sx - 0.18, -0.45), off(p, s, sx - 0.18, -0.45)], TIMBER, 0.04, 0.4, 0.3)
        # a tie every 0.9 m (two samples of 0.5 m ~ 1.0 m)
        if i % 2 == 0:
            zc = depth_key(p)
            if zc < 230:
                a, b = off(p, s, -1.15, 0.12, t, -0.13), off(p, s, 1.15, 0.12, t, -0.13)
                c, d = off(p, s, 1.15, 0.12, t, 0.13), off(p, s, -1.15, 0.12, t, 0.13)
                face(key - 0.02, [a, d, c, b], TIE, 0.12, 0.55, 0.55)
                face(key - 0.02, [a, b, (b[0], b[1] - 0.16, b[2]), (a[0], a[1] - 0.16, a[2])], TIE, 0.1, 0.32, 0.2)
        # rails as strokes
        for g in (-0.55, 0.55):
            pa, pb = project(off(p, s, g, 0.3)), project(off(q, s2, g, 0.3))
            if pa and pb:
                wpx = max(0.7, FOCAL * 0.075 / pa[2])
                col = hexc(fogged(STEEL, pa[2]))
                polys.append((key - 0.04, '<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="%s" stroke-width="%.2f" stroke-linecap="round"/>' % (pa[0], pa[1], pb[0], pb[1], col, wpx)))
                # the web's shadow under the head
                if wpx > 1.6:
                    pa2, pb2 = project(off(p, s, g, 0.2)), project(off(q, s2, g, 0.2))
                    polys.append((key - 0.035, '<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="%s" stroke-width="%.2f"/>' % (pa2[0], pa2[1], pb2[0], pb2[1], hexc(fogged(tuple(v * 0.45 for v in STEEL), pa[2])), wpx * 0.6)))


draw_track(MAIN, MAIN_PORTAL)
draw_track(BRANCH, BRANCH_PORTAL, skip_before=SWITCH_Z + 5)  # the turnout shares the main line's bed


def draw_bents():
    z = GULLY_Z - 24.0
    while z < GULLY_Z + 24.0:
        i = int((z - BRANCH[0][2]) / 0.5)
        p = BRANCH[i]
        if on_trestle(BRANCH, p):
            t, s = frame(BRANCH, i)
            key = depth_key(p) + 0.3
            cap = p[1] - 0.45
            gl = min(ground_at(*off(p, s, -1.6)[::2]), ground_at(*off(p, s, 1.6)[::2]))
            drop = cap - gl
            batter = 0.12 * drop
            for side_sign in (-1, 1):
                top = off(p, s, side_sign * 1.2, -0.45)
                bx = side_sign * (1.2 + batter)
                bot = off(p, s, bx, -0.45 - drop - 1.0)
                for dz in (-0.16, 0.16):
                    pass
                face(key, [off(top, s, -0.17, 0, t, -0.17), off(top, s, 0.17, 0, t, -0.17), off(bot, s, 0.17, 0, t, -0.17), off(bot, s, -0.17, 0, t, -0.17)], TIMBER, 0.05, 0.45, 0.5)
            # cap beam
            face(key - 0.01, [off(p, s, -1.5, -0.45, t, -0.18), off(p, s, 1.5, -0.45, t, -0.18), off(p, s, 1.5, -0.8, t, -0.18), off(p, s, -1.5, -0.8, t, -0.18)], TIMBER, 0.05, 0.45, 0.5)
            # cross braces
            ya, yb = -1.2, -0.45 - drop * 0.8
            for sgn in (1, -1):
                a1 = off(p, s, sgn * (1.25 + 0.12 * 0.75), ya, t, -0.2)
                b1 = off(p, s, -sgn * (1.2 + batter * 0.8), yb, t, -0.2)
                pa, pb = project(a1), project(b1)
                if pa and pb:
                    polys.append((key - 0.02, '<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="%s" stroke-width="%.2f"/>' % (pa[0], pa[1], pb[0], pb[1], hexc(fogged(tuple(v * 0.62 for v in TIMBER), pa[2])), max(0.8, FOCAL * 0.16 / pa[2]))))
            # a lamp on every fourth bent
            if int(round((z - GULLY_Z) / 4.0)) % 4 == 0:
                lp = project(off(p, s, 1.5, -0.2))
                if lp:
                    r = FOCAL * 0.9 / lp[2]
                    polys.append((key - 0.03, '<circle cx="%.1f" cy="%.1f" r="%.1f" fill="url(#glow)"/>' % (lp[0], lp[1], r * 4)))
                    polys.append((key - 0.031, '<circle cx="%.1f" cy="%.1f" r="%.1f" fill="%s"/>' % (lp[0], lp[1], max(1.2, r * 0.3), hexc(LAMP))))
        z += 4.0


draw_bents()


def draw_portal(track, portal):
    i = min(len(track) - 1, int((portal - track[0][2]) / 0.5))
    p = track[i]
    t, s = frame(track, i)
    key = depth_key(p) + 0.8
    # the rock face, its top following the hill just behind
    xs = [-9 + k * 1.5 for k in range(13)]
    top = []
    for sx in xs:
        q = off(p, s, sx, 0, t, 2.0)
        top.append((q[0], max(p[1] + 5.2, min(natural_height(q[0], q[2]), p[1] + 14)), q[2]))
    for k in range(len(xs) - 1):
        a = off(p, s, xs[k], -0.6)
        b = off(p, s, xs[k + 1], -0.6)
        ta = (a[0], top[k][1], a[2])
        tb = (b[0], top[k + 1][1], b[2])
        mid = (a[1] + ta[1]) / 2
        am, bm = (a[0], mid + rng.uniform(-0.8, 0.8), a[2] - rng.uniform(0, 0.6)), (b[0], mid + rng.uniform(-0.8, 0.8), b[2] - rng.uniform(0, 0.6))
        face(key, [a, am, bm], ROCK, 0.08)
        face(key, [a, bm, b], ROCK, 0.08)
        face(key, [am, ta, tb], ROCK, 0.08)
        face(key, [am, tb, bm], ROCK, 0.08)
    # the opening, dark, a timber set around it (posts and a cap, like the game's sets)
    hw, hh = 1.85, 3.5
    add_poly(key - 0.1, [off(p, s, -hw, -0.45), off(p, s, -hw, hh), off(p, s, hw, hh), off(p, s, hw, -0.45)], (0.07, 0.065, 0.06))
    # a little lamp light deep inside
    lp = project(off(p, s, 0.0, 1.6, t, 6))
    if lp:
        polys.append((key - 0.11, '<circle cx="%.1f" cy="%.1f" r="%.1f" fill="url(#glow)" opacity="0.6"/>' % (lp[0], lp[1], FOCAL * 2.2 / lp[2])))
    pw = 0.38
    for sgn in (-1, 1):
        x0 = sgn * hw
        x1 = sgn * (hw + pw)
        face(key - 0.12, [off(p, s, x0, -0.45, t, -0.3), off(p, s, x0, hh, t, -0.3), off(p, s, x1, hh, t, -0.3), off(p, s, x1, -0.45, t, -0.3)], TIMBER, 0.05, 0.6, 0.5)
    face(key - 0.13, [off(p, s, -hw - 0.7, hh, t, -0.35), off(p, s, -hw - 0.7, hh + 0.5, t, -0.35), off(p, s, hw + 0.7, hh + 0.5, t, -0.35), off(p, s, hw + 0.7, hh, t, -0.35)], TIMBER, 0.05, 0.6, 0.5)
    face(key - 0.13, [off(p, s, -hw - 0.7, hh + 0.5, t, -0.35), off(p, s, -hw - 0.7, hh + 0.5, t, 0.2), off(p, s, hw + 0.7, hh + 0.5, t, 0.2), off(p, s, hw + 0.7, hh + 0.5, t, -0.35)], TIMBER, 0.05, 0.6, 0.5)
    # the lamp on the cap
    lp = project(off(p, s, hw + 0.5, hh - 0.2, t, -0.5))
    if lp:
        r = FOCAL * 0.25 / lp[2]
        polys.append((key - 0.14, '<circle cx="%.1f" cy="%.1f" r="%.1f" fill="url(#glow)"/>' % (lp[0], lp[1], r * 14)))
        polys.append((key - 0.141, '<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" fill="%s"/>' % (lp[0] - r, lp[1] - r, 2 * r, 2 * r, hexc(LAMP))))


draw_portal(MAIN, MAIN_PORTAL)
draw_portal(BRANCH, BRANCH_PORTAL)


def draw_cart(track, z):
    i = int((z - track[0][2]) / 0.5)
    p = track[i]
    t, s = frame(track, i)
    key = depth_key(p) - 2.0
    y0 = 0.55
    # tub: bottom 1.1 x 1.5, top 1.45 x 1.9, height 0.85, above the wheels
    def corner(sx, f, y):
        return off(p, s, sx, y, t, f)
    b = [corner(-0.55, -0.75, y0), corner(0.55, -0.75, y0), corner(0.55, 0.75, y0), corner(-0.55, 0.75, y0)]
    u = [corner(-0.72, -0.95, y0 + 0.9), corner(0.72, -0.95, y0 + 0.9), corner(0.72, 0.95, y0 + 0.9), corner(-0.72, 0.95, y0 + 0.9)]
    # wheels
    for sx in (-0.55, 0.55):
        for f in (-0.5, 0.5):
            c = project(corner(sx, f, 0.62))
            if c:
                r = FOCAL * 0.3 / c[2]
                polys.append((key + 0.05, '<circle cx="%.1f" cy="%.1f" r="%.1f" fill="%s"/>' % (c[0], c[1], r, hexc(tuple(v * 0.45 for v in CART)))))
    # the inside: far wall, floor of ore
    face(key, [u[2], u[3], b[3], b[2]], CART, 0.0, 0.35, 0.3)  # far wall, inner side
    face(key - 0.01, [corner(-0.66, -0.85, y0 + 0.6), corner(0.66, -0.85, y0 + 0.6), corner(0.66, 0.85, y0 + 0.6), corner(-0.66, 0.85, y0 + 0.6)], (0.30, 0.27, 0.24), 0.0, 0.5, 0.4)
    for k in range(6):  # a few lumps of ore
        ox, of = rng.uniform(-0.45, 0.45), rng.uniform(-0.6, 0.6)
        a, bq, c = corner(ox - 0.18, of - 0.15, y0 + 0.62), corner(ox + 0.18, of - 0.1, y0 + 0.62), corner(ox, of + 0.05, y0 + 0.85)
        face(key - 0.02, [a, bq, c], ROCK, 0.15)
    # outer faces seen from behind and the sides
    face(key - 0.03, [b[0], b[1], u[1], u[0]], CART, 0.04)  # back
    face(key - 0.03, [b[0], u[0], u[3], b[3]], CART, 0.04)  # left
    face(key - 0.03, [b[1], b[2], u[2], u[1]], CART, 0.04)  # right
    # rims
    for a, c in ((u[0], u[1]), (u[1], u[2]), (u[0], u[3])):
        pa, pc = project(a), project(c)
        polys.append((key - 0.04, '<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="%s" stroke-width="%.1f" stroke-linecap="round"/>' % (pa[0], pa[1], pc[0], pc[1], hexc(tuple(v * 1.35 for v in CART)), FOCAL * 0.07 / pa[2])))
    # the lamp's pool on the track ahead
    lp = project(off(p, s, 0, 0.1, t, 7))
    if lp:
        polys.append((key - 0.05, '<ellipse cx="%.1f" cy="%.1f" rx="%.1f" ry="%.1f" fill="url(#glow)" opacity="0.55"/>' % (lp[0], lp[1], FOCAL * 3.0 / lp[2], FOCAL * 1.3 / lp[2])))


draw_cart(MAIN, 10.0)

PINE = (0.22, 0.38, 0.20)


def draw_pines():
    trng = random.Random(7)
    placed = 0
    tries = 0
    keep_clear = []
    for track, pz in TRACKS:
        q = project(track[-1])
        keep_clear.append((q[0], q[1], q[2]))
    for zt in (GULLY_Z - 12, GULLY_Z, GULLY_Z + 12):
        q = project((branch_x(zt), branch_y(zt), zt))
        keep_clear.append((q[0], q[1] + 40, q[2]))
    while placed < 190 and tries < 6000:
        tries += 1
        z = 45 + (trng.random() ** 1.6) * 300
        x = (trng.random() * 2 - 1) * (z + 40) * 0.62
        if vnoise(x * 0.025, z * 0.025, 31) < 0.52:
            continue  # pines grow in clumps
        if any(nearest(tr, x, z)[0] < 9 for tr, _ in TRACKS):
            continue
        if any(abs(x - track[-1][0]) < 16 and 0 < z - pz < 40 for track, pz in TRACKS):
            continue  # not on the portal faces
        y, under = mesh_height(x, z)
        if under is None:
            continue
        if y > 34:
            continue
        hgt = trng.uniform(5.5, 10.0)
        base_px, top_px = project((x, y, z)), project((x, y + hgt, z))
        if any(abs(base_px[0] - fx) < 110 and top_px[1] < fy + 30 and base_px[2] < fz for fx, fy, fz in keep_clear):
            continue  # nothing in front of the portals or the trestle
        r = hgt * 0.3
        # sorted with the facet it stands on, so the facets in front of that one cover its foot
        key = max(depth_key(v) for v in under) - 0.01
        ang = trng.uniform(0, 1)
        tip = (x, y + hgt, z)
        # a cone of five facets, seen from the camera: draw the far ones first
        n = 5
        base = [(x + math.cos(2 * math.pi * (k + ang) / n) * r, y + hgt * 0.22, z + math.sin(2 * math.pi * (k + ang) / n) * r) for k in range(n)]
        tr_ = [(x - 0.2, y - 3.0, z), (x + 0.2, y - 3.0, z), (x + 0.2, y + hgt * 0.25, z), (x - 0.2, y + hgt * 0.25, z)]
        face(key, tr_, TIMBER, 0.0, 0.4, 0.3)
        facets = []
        for k in range(n):
            a, b = base[k], base[(k + 1) % n]
            mid = ((a[0] + b[0]) / 2, (a[2] + b[2]) / 2)
            facets.append((-((mid[0] - CAM[0]) ** 2 + (mid[1] - CAM[2]) ** 2), [a, b, tip]))
        facets.sort()
        for j, (_, f) in enumerate(facets):
            face(key - 0.001 * (j + 1), f, PINE, 0.08, 0.55, 0.7)
        placed += 1


draw_pines()

# ---------------------------------------------------------------- the sky


def clouds():
    out = []
    for cx, cy, sc in ((260, 70, 1.0), (980, 95, 0.8), (1620, 55, 1.15), (1330, 150, 0.5), (560, 165, 0.45)):
        n = 7
        for k in range(n):
            x = cx + (k - n / 2) * 34 * sc + rng.uniform(-8, 8)
            y = cy + rng.uniform(-10, 10) * sc
            r = rng.uniform(26, 46) * sc * (1.0 - abs(k - n / 2) / n)
            pts = []
            m = 6
            for j in range(m):
                a = math.pi * 2 * j / m + rng.uniform(-0.2, 0.2)
                rr = r * rng.uniform(0.8, 1.1)
                pts.append((x + math.cos(a) * rr * 1.4, y + math.sin(a) * rr * 0.75))
            for j in range(m):
                a, b = pts[j], pts[(j + 1) % m]
                lit = 0.93 + 0.07 * (-(math.sin(math.pi * 2 * (j + 0.5) / m)))
                c = (lit, lit, min(1.0, lit + 0.04))
                out.append('<polygon points="%.1f,%.1f %.1f,%.1f %.1f,%.1f" fill="%s"/>' % (x, y, a[0], a[1], b[0], b[1], hexc(c)))
    return "\n".join(out)


def main():
    polys.sort(key=lambda kp: -kp[0])
    here = os.path.dirname(os.path.abspath(__file__))
    out = os.path.join(here, "..", "site", "wallpaper.svg")
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        f.write('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 %d %d" preserveAspectRatio="xMidYMid slice">\n' % (W, H))
        f.write('<defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1">'
                '<stop offset="0" stop-color="#2a63c9"/><stop offset="0.45" stop-color="#6c9fe3"/>'
                '<stop offset="0.62" stop-color="%s"/></linearGradient>' % hexc(FOG))
        f.write('<radialGradient id="glow"><stop offset="0" stop-color="#ffd28c" stop-opacity="0.9"/>'
                '<stop offset="0.35" stop-color="#ffc070" stop-opacity="0.35"/>'
                '<stop offset="1" stop-color="#ffb060" stop-opacity="0"/></radialGradient></defs>\n')
        f.write('<rect width="%d" height="%d" fill="url(#sky)"/>\n' % (W, H))
        f.write('<g stroke-linejoin="round">\n' + clouds() + "\n</g>\n")
        f.write('<g stroke-width="0.7" stroke-linejoin="round">\n')
        for _, s in polys:
            f.write(s + "\n")
        f.write("</g>\n</svg>\n")
    print("wrote", os.path.normpath(out), len(polys), "shapes", os.path.getsize(out) // 1024, "KiB")


main()
