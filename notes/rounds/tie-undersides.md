# `tie-undersides`: a track seen from below shows its ties

**Where it stands (2026-12-27, 14:06, `endless-3`):** on main (`9489b3a`), the whole gate green with the landing. The user has not seen it in a ride yet: `ride-endless.cmd` still starts the game of the night (`3a28bf7`), without this. Frames a second were not measured, only triangles (below); the proof ride of the joined game (`into-the-game.md`, step 3) shows them.

## The user's words (`notes/DECISIONS.md`, 2026-12-27, 11:50 and 12:05)

Their note 13 of this morning's ride, marked "Love this", at a spot where another track runs overhead:

- *"this is also great but maybe we should render the bottom of the ties in situations like this?"*
- Asked whether a pane shall draw them: *"Yes, and land it unseen"*.

Their picture: `X:\Games\minecart-endless-2\notes\playtest\2026-12-27_09-56-50\note-13-flown-small.png` (and `note-13-small.png`). The spot again: `--seed 3882251377907651374 --place 3,-8,74 --over 10`, the camera line is in that folder's `notes.md` under note 13.

## The job

Find out why a tie does not show from below (no face there, a face turned the wrong way, or left out with distance), and make ties show from below wherever a rider can get under a track. The same wood as their tops and sides; nothing new that has a look of its own. If the rails or the stringers have the same fault from below, mend them alike and say so.

## It ends in

On main, whole gate green (`.\scripts\push.ps1 -Land -Quiet`). The user sees it in their next ride. For me, before and after of their spot from their camera, in your folder, and one line on what it costs: triangles in view at a crowded spot, before and after.

## What has to stay true

- The mine itself does not change: no mark and no golden file of the generation moves. If one does, stop and tell me.
- No more than a few percent more triangles in view; if it is more, tell me the number before landing (the user's goals for speed stand: `notes/orchestrator.md`, "Standing words").
- It lands before or after the joining of D and the curves (`notes/rounds/into-the-game.md`), never in between a pane's proof ride and its landing: ask me when.

## Whose files

The drawing code of the game, `crates/minecart/src/plugins` (not `devtools.rs`, not `endless.rs`). If the fault lies in `crates/minecart_gen` (`grown.rs`, `supports.rs`, `track/*` belong to the two panes of `into-the-game` meanwhile), tell me which file and wait for my word.

## Read now

This file; the top of `notes/rounds/mine-5.md`, which you wrote. After it your step 3 in `notes/rounds/into-the-game.md` waits for my word.

## If it cannot be done

Tell me (`.\scripts\tell.ps1 orchestrator "<text>"`) what is in the way and what the choices are. If your memory has been summarized more than once, say so before you start.

## What was wrong, and what was done

- **The bottom was left out on purpose.** The slab a tie is made of has no bottom, with the words "the bottom is never seen": true on the ground, not under a track in the air. Past 26 m a track is drawn as plain boxes, and there the ties and the rails both had no bottom.
- **Now** a tie has its bottom in the same wood as its sides, near by and from afar, and a rail its underside from afar too (near by it always had one). The long timbers under the ties, the caps and the switch stand's ties were whole already. (`build_ties` in `track.rs`, `from_afar` in `place.rs`.)
- **A test that would have caught it**, in the five places with a name: it looks straight up at every seventh tie and at a rail beside it, near by and from afar. Before the mend about half of the looks met nothing; now over 99 in 100 meet wood or steel, the same number near by and from afar. A few looks (2 to 8 a place) meet neither; where was not looked for.

**What it costs**, the most triangles in view anywhere along the rails, before and after:

| Place | Looking ahead | Looking round, zoomed out |
|---|---|---|
| cave | 712,118, 719,596 (+1.1 %) | 955,264, 966,460 (+1.2 %) |
| chasm | 854,962, 862,082 (+0.8 %) | 1,105,471, 1,117,647 (+1.1 %) |
| shaft | 505,367, 508,999 (+0.7 %) | 821,817, 830,885 (+1.1 %) |
| mine one | 635,635, 640,827 (+0.8 %) | 951,925, 961,985 (+1.1 %) |
| mine two, every way (the most crowded) | 855,682, 862,802 (+0.8 %) | 1,117,710, 1,129,596 (+1.1 %) |

Pictures a second were not measured. Nothing in `crates/minecart_gen` is touched, so the mine is the same.

**The user's spot from their camera:** `screenshots/endless-2/ties/before/view-01-small.png` and `after/view-01-small.png` in `X:\Games\minecart-endless-2` (not in git; the light there is that of `--place`, brighter than in the ride).
