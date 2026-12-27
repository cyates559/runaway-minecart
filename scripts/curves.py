"""Counts what rides through the new mine are made of (notes/rounds/same-curves.md).

    python scripts/curves.py rides.json [more.json ...]

The files come from `cargo run --release -p minecart_gen --example curves`.
"""
import collections
import json
import math
import sys


def spread(v):
    v = sorted(v)
    if not v:
        return "none"
    q = lambda f: v[int((len(v) - 1) * f)]
    return " / ".join(f"{q(f):.1f}" for f in (0, .1, .25, .5, .75, .9, 1))


def pieces(ride):
    for w in ride["way"]:
        for p in w["pieces"]:
            yield w, p


BENDS = ("Bend", "Sweep")


def count(name, rides):
    metres = sum(r["metres"] for r in rides)
    km = metres / 1000
    print(f"== {name}: {len(rides)} rides, {km:.0f} km")
    by = collections.Counter()
    for r in rides:
        for _, p in pieces(r):
            by[p[0]] += p[5]
    print("  metres by sort:", ", ".join(f"{k} {100 * v / metres:.0f}%" for k, v in by.most_common()))
    bends = [(w, p) for r in rides for w, p in pieces(r) if p[0] in BENDS]
    print(f"  bends a km {len(bends) / km:.1f}")
    print(f"  bends that tighten or open, a km {sum(p[6] for _, p in bends) / km:.1f}")
    print("  radius      ", spread([p[1] for _, p in bends]))
    print("  angle       ", spread([abs(p[2]) for _, p in bends]))
    print("  length      ", spread([p[5] for _, p in bends]))
    print("  bank        ", spread([p[3] for _, p in bends]))
    print("  radii laid  ", ", ".join(f"{k:.0f} m: {100 * v / len(bends):.0f}%" for k, v in
          sorted(collections.Counter(round(p[1]) for _, p in bends).items())) if len({p[1] for _, p in bends}) < 40 else "any")
    straights = [p[5] for r in rides for _, p in pieces(r) if p[0] == "Straight"]
    print("  straight    ", spread(straights))
    # What a rider feels: the slope and the speed at every spot.
    slope, speed = [], []
    for r in rides:
        spots = [s for w in r["way"] for s in w["spots"]]
        speed += [s[3] for s in spots]
        for a, b in zip(spots, spots[4:]):
            on = math.hypot(b[0] - a[0], b[2] - a[2])
            if 5 < on < 14:
                slope.append(math.degrees(math.atan2(a[1] - b[1], on)))
    print("  slope       ", spread(slope))
    print("  speed       ", spread(speed))
    high = collections.Counter(w["high"] for r in rides for w in r["way"] if w["high"])
    print("  special a 10 km:", ", ".join(f"{k} {10 * v / km:.1f}" for k, v in high.most_common()), f"(all {10 * sum(high.values()) / km:.1f})")
    lanes = sum(w.get("lanes", 0) for r in rides for w in r["way"])
    print(f"  beside another lane: {100 * lanes / metres:.0f}% of the way")
    # Bends of one sort: the same hand's turn, a like radius and a like angle as one of the last five.
    like = 0
    n = 0
    for r in rides:
        last = []
        for _, p in pieces(r):
            if p[0] not in BENDS:
                continue
            me = (p[1], abs(p[2]))
            n += 1
            like += any(abs(math.log(me[0] / o[0])) < .2 and abs(me[1] - o[1]) < 35 for o in last[-5:])
            last.append(me)
    print(f"  a bend much like one of the five before it: {100 * like / max(n, 1):.0f}%")
    for kind in ("Cavern", "Chasm", "Shaft", "Tunnels"):
        own = [p for w, p in bends if w["kind"] == kind]
        m = sum(w["to"] - w["from"] for r in rides for w in r["way"] if w["kind"] == kind)
        print(f"  {kind:8} {100 * m / metres:.0f}% of the way; radius {spread([p[1] for p in own])}; angle {spread([abs(p[2]) for p in own])}")


if __name__ == "__main__":
    for f in sys.argv[1:]:
        count(f.replace("\\", "/").split("/")[-1], json.load(open(f)))
