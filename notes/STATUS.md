# Status

**Phase:** B (implementation rounds). The release is v0.5.0 (R10, approved 2026-12-18). On 2026-12-23 the user said yes to a new mine, dug in places by crews (`notes/rounds/W2-third-look.md`). **Every round that is left, in order: `notes/PLAN.md`.**
**Next step:** the user is away for many hours (from 2026-12-25, 00:35) and asked for new panes to get us further: **`notes/rounds/night-panes.md`** (rules, who has which files, a brief for each). `impl-mine-2` gathers what they make for the user's return and starts the next ones. Round `mine-2` (`notes/rounds/mine-2.md`) is ridden once; its nine notes are what most of the panes mend.
**Carried over from R10:** "the missing part of the post" (19:18 session, note 3, 2,572 m) is untraced (`notes/rounds/plan-audit.md`, section 10).
**Review passes:** Phase A closed after 5 passes plus a user check-in (2026-11-27 to 2026-12-03). Retrospective in `notes/RETRO.md`.

**Keeping this file light** (RETRO review-r10 item 4; the gate enforces it): the round's pane keeps **Phase** and **Next step** true at every hand-off and names panes that exist. Each pane has **one short row**: its job, its state in a few words, and where its story is (its round file). Details, numbers and play-test history go in the round file, never here. The rows as they stood on 2026-12-18 are in `notes/STATUS-archive.md`.

## Pane log

| # | Agent | Job | State and where to read |
|---|---|---|---|
| 0 | (planning pane) | Game grill, `SPEC.md` v1, the relay process | Done; spawned `review-1`. `SPEC.md`, `notes/PROCESS.md` |
| 41 | `review-w2` | Side pane (Opus 5.6, max effort and ultracode by the user; worktree `X:\Games\minecart-review-w2`): reviews `impl-w2-d`'s decisions, on the user's word 2026-12-22; builds nothing | **Closed 2026-12-23.** Items 1 to 29 answered; the page and its dialog read whole and mended. `notes/rounds/W2-review.md` |
| 42 | `impl-w2-e` | Round W2, third look (Opus 5.6, Gaia; worktree `X:\Games\minecart-impl-w2-e`): ideas of its own for the world, the user grilled first; then the plan of every round left | The user's yes to the mine and to the plan, 2026-12-23; both panes of step 1 started. Closed 2026-12-23 on the user's word. `notes/rounds/W2-third-look.md`, `notes/PLAN.md` |
| 43 | `impl-yard-1` | Round `yard-1` (Opus 5.6, high effort; `X:\Games\minecart` on main): plunges, lanes and switches on the test yard | Started 2026-12-23. The list of laps is on main; first ride (plunges) ridden, all four stay. Handed to `impl-yard-1-b`. `notes/rounds/yard-1.md` "Hand-off" |
| 44 | `impl-mine-1` | Round `mine-1` (Opus 5.6, high effort; worktree `X:\Games\minecart-impl-mine-1`): the new mine's tracks | First ride ridden, grilled; the generator lays track, a fork every 390 m. Handed to `impl-mine-1-b`. `notes/rounds/mine-1.md` "As built" |
| 45 | `impl-yard-1-b` | Round `yard-1` continued (Opus 5.6; `X:\Games\minecart` on main): lanes, tilted switches, level crossings | All ridden, round done 2026-12-23. Closed on the user's word. `notes/rounds/yard-1.md` "The round in short" |
| 46 | `impl-mine-1-b` | Round `mine-1` continued (Opus 5.6, high effort; `X:\Games\minecart-impl-mine-1`, branch `impl-mine-1`): the mine's tracks | **Done 2026-12-24**; the last ride left to `mine-2` on the user's word. `notes/rounds/mine-1.md`, last two sections |
| 47 | `impl-yard-2` | Round `yard-2` (Opus 5.6, high effort; `X:\Games\minecart` on main): supports that hand over | Built and reviewed 2026-12-24 (`review-yard-2`, Fable 5.2, medium); **done**: ridden, *"they all look great"*; the one note mended; retro built, pane closed. `notes/rounds/yard-2.md` |
| 48 | `sound`, `obstacles`, then `faults` | The user's list for two days (worktrees `X:\Games\minecart-<name>`) | Started 2026-12-24. `faults` has landed; one question is open, banked bends (`notes/rounds/faults.md`). `sound` is stopped by the user. `obstacles` (Opus 5.6): **all that was picked is on main 2026-12-25, waits for the user's ride**, `--lap obstacles`; `review-obstacles` reads it (`notes/rounds/obstacles.md`). `notes/rounds/two-days.md` |
| 49 | `impl-mine-2` | Round `mine-2` (Opus 5.6, max effort; `X:\Games\minecart-impl-mine-1`, branch `impl-mine-1`): rock and timber | Three places **ridden by the user 2026-12-24, nine notes**. Since 2026-12-25 it writes no code: it starts panes, gathers what they make, keeps this file true. `notes/rounds/mine-2.md`, `notes/rounds/night-panes.md` |
| 50 | `env-retro-5` | Side pane (Opus 5.6; worktree `X:\Games\minecart-env-retro-5`): the five retro items of impl-mine-1-b | **Done 2026-12-24**, all five on main; closed on the user's word. `notes/RETRO.md` "What changed (env-retro-5)" |
| 51 | `impl-camera` | Side pane (Opus 5.6, high effort; worktree `X:\Games\minecart-impl-camera`): a note's camera that flies anywhere, the cart in the middle, zoom | **Built 2026-12-25, waits for the user's ride**: all three. Its questions are at the end of `notes/rounds/camera.md` |
| 52 | `mine-roof` | Side pane: rock over a track is held too; no thin rock | Started 2026-12-25. **No thin rock left over in the open caves: on main** (`cea2c22`). Next: timber where a track runs close over another. `notes/rounds/mine-roof.md` |
| 53 | `mine-passages` | Side pane: every passage round, or flat with timber that touches the rock | Started 2026-12-25. `night-panes.md` |
| 54 | `mine-far-rock` | Side pane: the flicker; no more rock drawn than the budget | **Both on main 2026-12-25** (`88a5f4d`), wait for the user's ride. Next: what is in view zoomed out. `notes/rounds/mine-far-rock.md` |
| 55 | `env-gate` | Side pane: a quicker test run at a landing, one at a time | Done 2026-12-25: builds and test runs take turns, libraries compiled once for all folders, the test run 248 s in place of 389. `notes/rounds/env-gate.md` |
| 56 | `menus-xp` | Side pane: the pause screen as a Windows XP desktop, behind an option | **On main 2026-12-25** (`744099e`), waits for the user: `--menus xp`, or the left stick clicked in the pause. Seven questions in `notes/rounds/menus-xp.md` |
| 57 | `site-controls` | Side pane: the website's controls window; then the Field Guide (`guide`). Lands nothing without the user | Controls **done 2026-12-25, waits for the user's word to go live**. `night-panes.md` |
| 58 | `mine-chores` | Side pane: `gen/mine/lines.rs` split up; the same rock on every machine: **both on main 2026-12-25** | Now: a place worked out quicker, same numbers (`night-panes.md`). The rock's mark follows when `mine-roof` and `mine-passages` are through. `notes/rounds/mine-chores.md` |
| 59 | `impl-mine-3` | Round `mine-3`, begun ahead of its grill while the user is away: from one place through the door into the next (`X:\Games\minecart-impl-mine-3`) | Built in its folder: two rides of over a kilometre (`mine-one.cmd`, `mine-two.cmd`). Lands next. `notes/rounds/mine-3.md` |
| 60 | `gravel` | Side pane: the gravel's sharp edges, ways to choose from | **On main 2026-12-25** behind `--gravel`, waits for the user's choice: four ways, any two together; `gravel.cmd` in its folder. `notes/rounds/gravel.md` |
| 61 | `impl-mine-4` | Round `mine-4`, its part without a picture, begun ahead: every switch works (`X:\Games\minecart-impl-mine-4`) | Started 2026-12-25. `night-panes.md` |

Panes 51 to 61 are Opus 5.6 at high effort, each in its own worktree `X:\Games\minecart-<name>`.
