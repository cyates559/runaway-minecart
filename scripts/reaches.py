"""The reach ladder's pictures on one page (round W1b).

Draws every station of the ladder of sizes (`minecart_gen::yard::use_reaches`) with the map
tool, six at a time, and writes `screenshots/w1b/reaches/index.html`: each support at its
growing sizes side by side, the 3D view over the cut, the numbers of the build under them.

    cargo build --release -p minecart_gen --example map
    python scripts/reaches.py            # draw all, then the page (about 25 minutes)
    python scripts/reaches.py --page     # the page only, from the pictures that are there
    python scripts/reaches.py 11 12      # draw these stations again, then the page

`screenshots/` is not tracked.
"""

import glob
import html
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "screenshots", "w1b", "reaches")
TOOL = os.path.join(ROOT, "target", "release", "examples", "map.exe")
STATIONS = 36


def draw(no: int) -> None:
    for old in glob.glob(os.path.join(OUT, f"reach_{no:02}_*.png")) + glob.glob(
        os.path.join(OUT, f"reach_cut_{no:02}*.png")
    ):
        os.remove(old)
    with open(os.path.join(OUT, f"log_{no}.txt"), "w", encoding="utf-8") as log:
        subprocess.run(
            [TOOL, "--reaches", "--first", str(no), "--station", str(no), "--out", OUT],
            cwd=ROOT,
            stdout=log,
            stderr=subprocess.STDOUT,
            check=False,
        )


def station(no: int) -> dict:
    """What the tool printed for a station: its name and the numbers of its support."""
    st = {"no": no, "name": f"station {no}", "facts": [], "floor": ""}
    path = os.path.join(OUT, f"log_{no}.txt")
    if not os.path.exists(path):
        return st
    for line in open(path, encoding="utf-8", errors="replace"):
        part = line.rstrip("\n").split("\t")
        if part[0] == "support" and len(part) > 3:
            st["name"] = part[2]
            st["facts"] = part[3:]
        elif line[:2].strip() == str(no) and not st["facts"]:
            # The what-is-around row (a station the game's own trestle holds has no
            # support line): the number, the name, then the distances.
            found = re.match(r"\s*\d+\s+(.*?)\s{2,}[\d.]+\s", line)
            if found:
                st["name"] = found.group(1)
    view = [
        p
        for p in glob.glob(os.path.join(OUT, f"reach_{no:02}_*.png"))
        if not p.endswith("-small.png")
    ]
    cut = os.path.join(OUT, f"reach_cut_{no:02}.png")
    st["view"] = os.path.basename(view[0]) if view else None
    st["cut"] = os.path.basename(cut) if os.path.exists(cut) else None
    return st


def page() -> str:
    stations = [station(no) for no in range(1, STATIONS + 1)]
    # Rows: a run of stations whose name begins alike (up to the first comma).
    rows: list[list[dict]] = []
    for st in stations:
        family = st["name"].split(",")[0]
        if rows and rows[-1][0]["name"].split(",")[0] == family:
            rows[-1].append(st)
        else:
            rows.append([st])
    out = [
        "<!doctype html><meta charset=utf-8><title>W1b: the reach ladder</title>",
        "<style>body{background:#16171c;color:#ddd;font:14px/1.4 system-ui,sans-serif;margin:16px}"
        "h1{font-size:20px}h2{font-size:17px;margin:28px 0 6px;color:#f0c674}"
        ".row{display:flex;gap:12px;flex-wrap:wrap}.cell{flex:1 1 420px;max-width:960px}"
        "img{width:100%;display:block;border:1px solid #333;margin-bottom:4px}"
        "b{color:#fff}.bad{color:#ff7b72}small{color:#9aa}</style>",
        "<h1>W1b: every support at growing sizes</h1>",
        "<p>Each row is one support, small to large. Top picture: the rock with the timber"
        " painted in. Bottom picture: a cut along the rails (left) and across them (right),"
        " the timber as lines, the rails yellow. Click a picture for its full size."
        " Say for each row up to which size it still looks right.</p>",
    ]
    for row in rows:
        out.append(f"<h2>{html.escape(row[0]['name'].split(',')[0])}</h2><div class=row>")
        for st in row:
            size = st["name"].split(",", 1)[1].strip() if "," in st["name"] else ""
            out.append("<div class=cell>")
            for img in (st["view"], st["cut"]):
                if img:
                    out.append(f"<a href='{img}'><img src='{img}' loading=lazy></a>")
            facts = " · ".join(
                f"<span class=bad>{html.escape(f)}</span>"
                if f == "sound false" or (f[0].isdigit() and not f.startswith("0 of") and "feet" in f)
                else html.escape(f)
                for f in st["facts"]
            )
            out.append(
                f"<b>{st['no']}. {html.escape(size or st['name'])}</b><br><small>{facts}</small></div>"
            )
        out.append("</div>")
    return "\n".join(out)


def main() -> None:
    os.makedirs(OUT, exist_ok=True)
    args = sys.argv[1:]
    if "--page" not in args:
        todo = [int(a) for a in args] or list(range(1, STATIONS + 1))
        with ThreadPoolExecutor(max_workers=6) as pool:
            list(pool.map(draw, todo))
    path = os.path.join(OUT, "index.html")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(page())
    print(f"wrote {path}")


if __name__ == "__main__":
    main()
