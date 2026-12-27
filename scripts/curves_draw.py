"""Draws rides through the new mine from above, a kilometre to a picture, and how steep they are
(notes/rounds/same-curves.md).

    python scripts/curves_draw.py out.svg "Today=today.json" "All three=all.json" [--cols 5]
"""
import json
import math
import sys

SIZE, GAP = 250, 14


def colour(deg):
    """Flat blue, usual grey, steep red."""
    t = max(-1.0, min(1.0, (deg - 6.3) / 6.0))
    base = (95, 95, 100)
    to = (214, 60, 40) if t > 0 else (30, 110, 210)
    return "#%02x%02x%02x" % tuple(round(a + (b - a) * abs(t) ** 0.8) for a, b in zip(base, to))


def stretches(rides, long=1000.0):
    for r in rides:
        spots, s = [], 0.0
        for x in (x for w in r["way"] for x in w["spots"]):
            if spots:
                step = math.dist(x[:3], spots[-1][1][:3])
                if step > 40:
                    spots = []
                    s = 0.0
                    continue
                s += step
            spots.append((s, x))
            if s >= long:
                yield spots
                spots, s = [], 0.0


def one(spots, x0, y0):
    out = []
    xs, zs = [p[1][0] for p in spots], [p[1][2] for p in spots]
    w = max(max(xs) - min(xs), max(zs) - min(zs), 1.0)
    # All pictures to one scale: 340 m across; longer ones are turned smaller.
    k = (SIZE - 20) / max(w, 340.0)
    cx, cz = (max(xs) + min(xs)) / 2, (max(zs) + min(zs)) / 2
    at = lambda p: (x0 + SIZE / 2 + (p[0] - cx) * k, y0 + SIZE / 2 + (p[2] - cz) * k)
    out.append(f'<rect x="{x0}" y="{y0}" width="{SIZE}" height="{SIZE}" fill="#fff" stroke="#ddd"/>')
    for i in range(0, len(spots) - 2, 2):
        a, b = spots[i][1], spots[min(i + 3, len(spots) - 1)][1]
        on = math.hypot(b[0] - a[0], b[2] - a[2])
        deg = math.degrees(math.atan2(a[1] - b[1], max(on, 0.1)))
        (p, q), (u, v) = at(a), at(spots[i + 2][1])
        out.append(f'<path d="M{p:.1f} {q:.1f}L{u:.1f} {v:.1f}" stroke="{colour(deg)}" stroke-width="2.4" stroke-linecap="round"/>')
    p, q = at(spots[0][1])
    out.append(f'<circle cx="{p:.1f}" cy="{q:.1f}" r="4.5" fill="#1a8f3c"/>')
    # How steep along the way.
    y1, h = y0 + SIZE + 4, 46
    out.append(f'<rect x="{x0}" y="{y1}" width="{SIZE}" height="{h}" fill="#f6f6f4" stroke="#ddd"/>')
    line = []
    for i in range(0, len(spots) - 4, 2):
        a, b = spots[i][1], spots[i + 4][1]
        on = math.hypot(b[0] - a[0], b[2] - a[2])
        deg = max(-4.0, min(20.0, math.degrees(math.atan2(a[1] - b[1], max(on, 0.1)))))
        line.append(f"{x0 + spots[i][0] / 1000 * SIZE:.1f},{y1 + 4 + (deg + 4) / 24 * (h - 8):.1f}")
    out.append(f'<polyline points="{" ".join(line)}" fill="none" stroke="#444" stroke-width="1.3"/>')
    return out


def main():
    args = sys.argv[1:]
    cols = 5
    if "--cols" in args:
        i = args.index("--cols")
        cols = int(args[i + 1])
        del args[i:i + 2]
    out, y = [], 10
    for a in args[1:]:
        name, f = a.split("=", 1)
        # One kilometre out of each ride's middle, so that no two are of one place.
        rides = json.load(open(f))
        some = []
        for r in rides:
            own = list(stretches([r]))
            if own:
                some.append(own[min(1, len(own) - 1)])
        some = some[:cols]
        out.append(f'<text x="10" y="{y + 18}" font-family="Segoe UI, sans-serif" font-size="19" fill="#222">{name}</text>')
        for i, s in enumerate(some):
            out += one(s, 10 + i * (SIZE + GAP), y + 28)
        y += SIZE + 100
    w = 10 + cols * (SIZE + GAP)
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {y}" width="{w}" height="{y}"><rect width="{w}" height="{y}" fill="#fbfbf9"/>' + "".join(out) + "</svg>"
    open(args[0], "w", encoding="utf-8").write(svg)


if __name__ == "__main__":
    main()
