# Status

**Phase:** B (implementation rounds). The release is v0.5.0 (R10, approved 2026-12-18). On 2026-12-23 the user said yes to a new mine, dug in places by crews (`notes/rounds/W2-third-look.md`). **Every round that is left, in order: `notes/PLAN.md`.**
**Next step:** one pane leads, the `orchestrator` (`notes/orchestrator.md`; for the user, `notes/now.html`). At work: `endless-2` (row 77, round `mine-5`: the endless mine in the game, `notes/rounds/mine-5.md`), `rock-support` (row 78: when rock may hold the track up, pictures for the user). Every other pane rests. Round `mine-2` is ridden twice and not finished.
**Carried over from R10:** "the missing part of the post" (19:18 session, note 3, 2,572 m) is untraced (`notes/rounds/plan-audit.md`, section 10).
**Review passes:** Phase A closed after 5 passes plus a user check-in (2026-11-27 to 2026-12-03). Retrospective in `notes/RETRO.md`.

**Keeping this file light** (RETRO review-r10 item 4; the gate enforces it): the round's pane keeps **Phase** and **Next step** true at every hand-off and names panes that exist. Each pane has **one short row**: its job, its state in a few words, and where its story is (its round file). Details, numbers and play-test history go in the round file, never here. The rows as they stood on 2026-12-18 are in `notes/STATUS-archive.md`.

## Pane log

| # | Agent | Job | State and where to read |
|---|---|---|---|
| 0 | (planning pane) | Game grill, `SPEC.md` v1, the relay process | Done; spawned `review-1`. `SPEC.md`, `notes/PROCESS.md` |
| 53 | `mine-passages` | Side pane: every passage round, or flat with timber that touches the rock | **On main 2026-12-25**, waits for the user's look: `screenshots/mine-passages/index.html` in `X:\Games\minecart-mine-passages`; what I chose for the user to say no to is in `notes/rounds/mine-passages.md` |
| 54 | `mine-far-rock` | The flicker; no more rock than the budget | On main 2026-12-25; pane closed. `notes/rounds/mine-far-rock.md` |
| 55 | `env-gate` | A quicker test run, one at a time | Done 2026-12-25; pane closed. `notes/rounds/env-gate.md` |
| 56 | `menus-xp` | Side pane: the pause screen as a Windows XP desktop | **It is the pause screen, the old menu is gone** (user, 2026-12-25). "tools", a new seed line. Pane closed 2026-12-26. `notes/rounds/menus-xp.md` |
| 57 | `site-controls` | Side pane: the website's controls window; then the Field Guide (`guide`). Lands nothing without the user | Controls **done 2026-12-25, waits for the user's word to go live**. `night-panes.md` |
| 58 | `mine-chores` | Side pane: `gen/mine/lines.rs` split up; the same rock on every machine; a place worked out quicker | **On main 2026-12-25**: all three, the lines in a twelfth of the time. The rock's time and its mark follow when `mine-roof` and `mine-passages` are through. `notes/rounds/mine-chores.md` |
| 59 | `impl-mine-3` | Round `mine-3`, begun ahead: from one place through the door into the next | On main 2026-12-25, waits for the user's ride (ride version, entries 4 and 5); pane closed. `notes/rounds/mine-3.md` |
| 60 | `gravel` | Side pane: the gravel's sharp edges, ways to choose from | **On main 2026-12-25** behind `--gravel`, the user chose D; pane closed 2026-12-26: four ways, any two together; `gravel.cmd` in its folder. `notes/rounds/gravel.md` |
| 61 | `impl-mine-4` | Round `mine-4`, begun ahead: every switch works | On main 2026-12-25, waits for the user's ride (ride version, entries 6 and 7); pane closed. `notes/rounds/mine-4.md` |
| 62 | `fresh-eyes` | Rode all that was new without a window; changed no code | Two lists 2026-12-25; pane closed. `notes/rounds/fresh-eyes.md` |
| 63 | `impl-mine-5` | Round `mine-5`, its part without a picture, begun ahead: no end (`X:\Games\minecart-impl-mine-5`) | Started 2026-12-25. `night-panes.md` |
| 64 | `mine-shape` | Side pane: no more boxes in the new mine's rock, no ruled edges, no flat plates overhead (`X:\Games\minecart-mine-shape`) | Started 2026-12-25 on `fresh-eyes`' first list. `night-panes.md` |
| 65 | `orchestrator` | Leads: talks with the user, keeps the plan, directs the panes, builds nothing (Fable 5.2, medium effort; `X:\Games\minecart-orchestrator`) | Started 2026-12-25. `.claude/skills/orchestrator/SKILL.md`, `notes/orchestrator.md` |
| 66 | `tunnel-pictures` | Side pane (Opus 5.6, high effort): pictures of the three tunnel ideas, no code for the game | Page done 2026-12-25, the user agrees with its pick; pane closed 2026-12-26. `notes/rounds/tunnel-pictures.md` |
| 67 | `detail-cost` | Side pane (Opus 5.6, high effort): measures what rock costs that never changes before the rider; lands no code | Measured on Gaia, zeus and Cronus 2026-12-25; the user chose mixed. Pane closed 2026-12-26. `notes/rounds/detail-cost.md` |
| 68 | `ride-check` | Starts and rides the ride version before the user is told; changes no code | Two checks 2026-12-25; rests. `notes/rounds/ride-check.md` |
| 69 | `gravel-d` | Side pane (Opus 5.6, high effort): the heaps become the game's gravel edge, at no cost the rider feels | **On main 2026-12-25** (d5e288e); the user's tuned heaps (C) on main 2026-12-26 (85fe812); pane closed. `notes/rounds/gravel-d.md` |
| 70 | `rock-mixed` | Side pane (Opus 5.6, high effort): the rock the user chose (fixed when dug, bigger pieces mixed in), without its flicker and black faces | Step one done 2026-12-26, both parts done 2026-12-26 on its branch (the shaft's hanging slab too), the user rode it, on main through `rock-game`; pane closed. `notes/rounds/rock-mixed.md` |
| 71 | `tunnel-shapes` | Side pane (Opus 5.6, high effort): the three tunnel ideas built to ride; lands no code | Built 2026-12-26 on its local branch, the user rode and accepted them, on main through `tunnel-land`; pane closed. `notes/rounds/tunnel-shapes.md` |
| 72 | `dig-speed` | Side pane (Opus 5.6, high effort): `mine-chores`' quicker digging onto main without `mine-roof`, if the rock stays the same | **On main 2026-12-26** (4564695): a place's rock in under a third of the time, the same in every digit; pane closed. `notes/rounds/dig-speed.md` |
| 73 | `endless` | Side pane (Opus 5.6, high effort): the mine without an end on today's main, on a branch: the dead door dug again, and whether a place is ever late; lands no code | Done 2026-12-26; the dead-door mend on main (1f60939), the rest on its branch for `mine-5`. Pane closed. `notes/rounds/endless.md` |
| 74 | `rock-game` | Side pane (Opus 5.6, high effort): the mended mixed rock becomes the game's rock on main | **On main 2026-12-26** (77f68f1); pane closed. `notes/rounds/rock-game.md` |
| 75 | `camera-bends` | Side pane (Opus 5.6, high effort): where the riding camera catches in a bend, shown; changes nothing | Page done 2026-12-26; the user chose (second cart by default, both kept). **Two cameras on main 2026-12-26** (14758af), the user rode them; rests. `notes/rounds/camera-two.md` |
| 76 | `tunnel-land` | Side pane (Opus 5.6, high effort): `tunnel-shapes`' three tunnel shapes onto main, on the mixed rock | **On main 2026-12-26** (0cd7733), the almost black faces in the walls mended after it, waits for the user's ride; rests. `notes/rounds/tunnel-land.md` |
| 77 | `endless-2` | Side pane (Opus 5.6, high effort): the mine without an end, first step: no place late, all cores with a setting; on a branch | Done 2026-12-26: no place late on Gaia or the MacBook; its quicker drawing on main (f15db82), the rest on its branch. **Builds `mine-5` since 2026-12-26** (the user's go). `notes/rounds/mine-5.md` |
| 78 | `rock-support` | Side pane (Opus 5.6, high effort): when rock may hold the track up; research and pictures of the user's spot, lands no code | Started 2026-12-26. `notes/rounds/rock-support.md` |

Panes 51 to 64 are Opus 5.6 at high effort, each in its own worktree `X:\Games\minecart-<name>`.
