# Status

**Phase:** B (implementation rounds). The release is v0.5.0 (R10, approved 2026-12-18). On 2026-12-23 the user said yes to a new mine, dug in places by crews (`notes/rounds/W2-third-look.md`). **Every round that is left, in order: `notes/PLAN.md`.**
**Next step:** one pane leads, the `orchestrator` (`notes/orchestrator.md`; for the user, `notes/now.html`). The user is away for the night of 2026-12-25 (`notes/DECISIONS.md`, "the night"). At work: `gravel-d` (the heaps as the user tuned them, C), `rock-game` (row 74), `endless` (lands the dead-door mend); no code lands before the user has looked. Every other pane rests. Round `mine-2` is ridden twice and not finished.
**Carried over from R10:** "the missing part of the post" (19:18 session, note 3, 2,572 m) is untraced (`notes/rounds/plan-audit.md`, section 10).
**Review passes:** Phase A closed after 5 passes plus a user check-in (2026-11-27 to 2026-12-03). Retrospective in `notes/RETRO.md`.

**Keeping this file light** (RETRO review-r10 item 4; the gate enforces it): the round's pane keeps **Phase** and **Next step** true at every hand-off and names panes that exist. Each pane has **one short row**: its job, its state in a few words, and where its story is (its round file). Details, numbers and play-test history go in the round file, never here. The rows as they stood on 2026-12-18 are in `notes/STATUS-archive.md`.

## Pane log

| # | Agent | Job | State and where to read |
|---|---|---|---|
| 0 | (planning pane) | Game grill, `SPEC.md` v1, the relay process | Done; spawned `review-1`. `SPEC.md`, `notes/PROCESS.md` |
| 48 | `sound`, `obstacles`, then `faults` | The user's list for two days (`faults` and `obstacles` closed 2026-12-25) | Started 2026-12-24. `faults` has landed; one question is open, banked bends (`notes/rounds/faults.md`). `sound` is stopped by the user. `obstacles` (Opus 5.6): **all that was picked is on main 2026-12-25, waits for the user's ride**, `--lap obstacles`; reviewed and mended (`notes/rounds/obstacles.md`). `notes/rounds/two-days.md` |
| 49 | `impl-mine-2` | Round `mine-2` (Opus 5.6, max effort; `X:\Games\minecart-impl-mine-1`, branch `impl-mine-1`): rock and timber; in the night of 2026-12-25 it coordinated the others | **Handed over to `orchestrator` 2026-12-25**; answers questions until it is closed. The ride version lies in its folder (`ride.cmd`). `notes/rounds/mine-2.md`, `notes/rounds/night-panes.md` |
| 51 | `impl-camera` | Side pane (Opus 5.6, high effort; worktree `X:\Games\minecart-impl-camera`): a note's camera that flies anywhere, the cart in the middle, zoom | **Built 2026-12-25, waits for the user's ride**: all three. Its questions are at the end of `notes/rounds/camera.md` |
| 52 | `mine-roof` | Side pane: rock over a track is held too; no thin rock | Started 2026-12-25. **No thin rock left over in the open caves: on main** (`cea2c22`). Next: timber where a track runs close over another. `notes/rounds/mine-roof.md` |
| 53 | `mine-passages` | Side pane: every passage round, or flat with timber that touches the rock | **On main 2026-12-25**, waits for the user's look: `screenshots/mine-passages/index.html` in `X:\Games\minecart-mine-passages`; what I chose for the user to say no to is in `notes/rounds/mine-passages.md` |
| 54 | `mine-far-rock` | The flicker; no more rock than the budget | On main 2026-12-25; pane closed. `notes/rounds/mine-far-rock.md` |
| 55 | `env-gate` | A quicker test run, one at a time | Done 2026-12-25; pane closed. `notes/rounds/env-gate.md` |
| 56 | `menus-xp` | Side pane: the pause screen as a Windows XP desktop | **It is the pause screen, the old menu is gone** (user, 2026-12-25). "tools", a new seed line. The user rides with it next. `notes/rounds/menus-xp.md` |
| 57 | `site-controls` | Side pane: the website's controls window; then the Field Guide (`guide`). Lands nothing without the user | Controls **done 2026-12-25, waits for the user's word to go live**. `night-panes.md` |
| 58 | `mine-chores` | Side pane: `gen/mine/lines.rs` split up; the same rock on every machine; a place worked out quicker | **On main 2026-12-25**: all three, the lines in a twelfth of the time. The rock's time and its mark follow when `mine-roof` and `mine-passages` are through. `notes/rounds/mine-chores.md` |
| 59 | `impl-mine-3` | Round `mine-3`, begun ahead: from one place through the door into the next | On main 2026-12-25, waits for the user's ride (ride version, entries 4 and 5); pane closed. `notes/rounds/mine-3.md` |
| 60 | `gravel` | Side pane: the gravel's sharp edges, ways to choose from | **On main 2026-12-25** behind `--gravel`, waits for the user's choice: four ways, any two together; `gravel.cmd` in its folder. `notes/rounds/gravel.md` |
| 61 | `impl-mine-4` | Round `mine-4`, begun ahead: every switch works | On main 2026-12-25, waits for the user's ride (ride version, entries 6 and 7); pane closed. `notes/rounds/mine-4.md` |
| 62 | `fresh-eyes` | Rode all that was new without a window; changed no code | Two lists 2026-12-25; pane closed. `notes/rounds/fresh-eyes.md` |
| 63 | `impl-mine-5` | Round `mine-5`, its part without a picture, begun ahead: no end (`X:\Games\minecart-impl-mine-5`) | Started 2026-12-25. `night-panes.md` |
| 64 | `mine-shape` | Side pane: no more boxes in the new mine's rock, no ruled edges, no flat plates overhead (`X:\Games\minecart-mine-shape`) | Started 2026-12-25 on `fresh-eyes`' first list. `night-panes.md` |
| 65 | `orchestrator` | Leads: talks with the user, keeps the plan, directs the panes, builds nothing (Fable 5.2, medium effort; `X:\Games\minecart-orchestrator`) | Started 2026-12-25. `.claude/skills/orchestrator/SKILL.md`, `notes/orchestrator.md` |
| 66 | `tunnel-pictures` | Side pane (Opus 5.6, high effort): pictures of the three tunnel ideas, no code for the game | Page done 2026-12-25, the user agrees with its pick; rests. `notes/rounds/tunnel-pictures.md` |
| 67 | `detail-cost` | Side pane (Opus 5.6, high effort): measures what rock costs that never changes before the rider; lands no code | Measured on Gaia, zeus and Cronus 2026-12-25; the user chose mixed. Rests. `notes/rounds/detail-cost.md` |
| 68 | `ride-check` | Starts and rides the ride version before the user is told; changes no code | Two checks 2026-12-25; rests. `notes/rounds/ride-check.md` |
| 69 | `gravel-d` | Side pane (Opus 5.6, high effort): the heaps become the game's gravel edge, at no cost the rider feels | **On main 2026-12-25** (d5e288e); a page to tune the heaps waits for the user's pick. Rests. `notes/rounds/gravel-d.md` |
| 70 | `rock-mixed` | Side pane (Opus 5.6, high effort): the rock the user chose (fixed when dug, bigger pieces mixed in), without its flicker and black faces | Step one done 2026-12-26, both parts done 2026-12-26 on its branch (the shaft's hanging slab too), waits for the user's ride; rests. `notes/rounds/rock-mixed.md` |
| 71 | `tunnel-shapes` | Side pane (Opus 5.6, high effort): the three tunnel ideas built to ride; lands no code | Built 2026-12-26 on its local branch, waits for the user's ride; rests, keep its folder. `notes/rounds/tunnel-shapes.md` |
| 72 | `dig-speed` | Side pane (Opus 5.6, high effort): `mine-chores`' quicker digging onto main without `mine-roof`, if the rock stays the same | **On main 2026-12-26** (4564695): a place's rock in under a third of the time, the same in every digit. Rests. `notes/rounds/dig-speed.md` |
| 73 | `endless` | Side pane (Opus 5.6, high effort): the mine without an end on today's main, on a branch: the dead door dug again, and whether a place is ever late; lands no code | Done 2026-12-26 on its branch; a page for the user. Rests. `notes/rounds/endless.md` |
| 74 | `rock-game` | Side pane (Opus 5.6, high effort): the mended mixed rock becomes the game's rock on main | Started 2026-12-26. `notes/rounds/rock-game.md` |

Panes 51 to 64 are Opus 5.6 at high effort, each in its own worktree `X:\Games\minecart-<name>`.
