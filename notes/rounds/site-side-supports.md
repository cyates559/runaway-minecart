# Site: side supports in the Field Guide (handoff from `site-xp`, 2026-12-18)

**The ask (user, 2026-12-18):** *"lets spin up a new pane here to work on putting this diagram in the website (along with the existing diagram."* "This diagram" is the artifact **Side supports: every piece and its name** (`https://claude.ai/artifact/BJz4DtrGCv4VLXTZPJMA5s`, private to the user); "the existing diagram" is the Field Guide window already on the site (`site/index.html`, `#guide`), itself made from the user's first artifact (`https://claude.ai/artifact/5dxrFQRw6QtngS5F7cXRoW`). So: both on the site. Nothing is built yet.

**Where the work happens:** worktree `X:\Games\minecart-site`, branch `site-xp`. Other panes use `X:\Games\minecart`, `..\minecart-review` and `..\minecart-pr-1`; leave them alone.

## The source drawings

`python scripts/side_supports_page.py out.html` writes the artifact page: hand-placed inline SVG from Python, with helpers for beams, track, labels and arrows. Four figures: (1) a bent beside a wall bracket, looking along the track; (2) brackets along a hall wall handing over to bents; (3) a helix core, sliced and from above; (4) a hall with rim, touch-down and cutting. Delete the script if the site version no longer needs it.

## How the Field Guide works today

- Four tabs, each an SVG view (`.dg`): the set end-on, along the wall, trestle and crib, the switch from above. Some shapes are in the HTML, the rest are drawn by the script at the end of the page.
- A shape names its terms in `data-term` (space-separated; **the first is the one a click picks**). `TERMS` in the script holds each term's id, home view, name and text. `pick(id, fromList)` selects; a second click on the picked term deselects (user). `#guide/<term>` opens on a term. A yellow tooltip names the piece under the pointer.
- The game's colours, one flat 2D style; player words.

## To grill the user on (nothing here is decided)

1. **None of it is in the game.** Brackets, the helix core, open halls in the R10.5 sense and cuttings are being grilled by `grill-r10-5` right now; the answers may change the drawings. The guide so far describes only what is built. Show them marked as planned, wait for the round, or something else?
2. **Form:** new tabs in the Field Guide (it would go from four to up to eight), a grouped or second guide window, or fewer figures.
3. **Which figures:** the fourth (rim, touch-down, cutting) explains the pane's questions more than the mine.
4. **The helix core's shape is site-xp's guess**, not a decision: a ring of posts just inside the track, because helixes are 36 to 90 m across (radius 18 to 45 m in `planner.rs`) and a central tower would need arms of 18 m or more. Read DECISIONS and `notes/rounds/R10.5.md` (once written) for what the user chose.

The artifact's section on what each answer to the pane's question means is for the user, not for the site.

## Habits that worked

- Preview: `python -m http.server 8765 --bind 127.0.0.1` from `site/` (background). `site-xp`'s server may still hold the port; check first.
- Screenshots: headless Edge with a fresh `--user-data-dir`. Click tests: a temporary `_t.html` in `site/` that loads the page in an iframe and prints results, read with `--dump-dom`, then deleted.
- Check a 390 px wide phone layout; wide drawings need their own sideways scroll or a legible reflow.
- A commit with no Rust staged skips the slow cargo gate. Do not run cargo while the user plays.
- **Deploying is a push to GitHub `main`, only on the user's word for that change:** merge `main` into `site-xp`, then `git merge --ff-only site-xp` in `X:\Games\minecart`, push `github main` and `zeus main` (the remote was `origin` until 2026-12-19), and check the live page after about 80 s.

## Open from `site-xp`

- The user still has to tick **Enforce HTTPS** (GitHub, Settings, Pages); plain http does not redirect.
- Never seen on screen: the game window's icon, the macOS app icon, and whether the far pine at the wallpaper's top right still floats.

## As built (`site-guide`, 2026-12-18)

- One Field Guide window, two chapters (`#chapters`): views and name boxes carry `data-chapter`; `show(i)` switches chapter by itself, so `#guide/<term>` and list picks work across both. 13 new terms, 30 in all.
- Views 4 to 7 (`.dg.side`) are drawn by the page's script (`bracket`, `hallwall`, `helixcore`, `openhall`). `scripts/side_supports_page.py` is deleted (git history and the artifact have it).
- **To correct when the game builds them:** the bracket and hall wall in R10.7, the core in R10.8, the touch-down and cutting in R10.6. The bracket limits (4 m, 8 m) are left out on purpose.
- Two old facts corrected in chapter 1: trestle posts are plumb (drawn and described as leaning), and timber takes over above 8 degrees of grade, not 4.
- Headless Edge: a page that scrolls to `#guide/...` screenshots blank, so load it in an iframe shifted up; Edge may not exit after writing, so kill it by its `--user-data-dir`.
- Third chapter, "The cart" (view 8, `headlight`): the hooded headlight of PR #3, sizes from `cart_model.rs`; 35 terms in all. Change it if `lamp_case` changes.
- Cart anatomy (views 8 to 10: `cartside`, `cartcut`, `cartwheel`; the headlight is view 11): metres from the Planked preset and `build_tub` / `build_wheel` / `light_layout`. 50 terms, 51 in December (`noel`). The rails are drawn about 3 cm further out than in the game, where the flange overlaps the rail's head. Change these drawings if the preset or the cart model changes.
