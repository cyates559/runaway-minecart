# Review of pull request #1: Christmas lights on the minecart (December only)

Reviewer: `review-pr1` (a pane on Gaia), 2026-12-18 night, at Carsen's request: *"I watched it in-game, I mostly want a code review... we could optimize anything we see worth optimizing"*. Contributor: Haley (haldape), branch `christmas-lights`, two commits (`4bf644f` the code, `9cb3978` the notes).

**Recommendation: merge, with the one extra commit on `pr-1-review`** (a test; no behaviour change). Merging as is would also be fine. Nothing needs to go back to the contributor.

This is a careful first contribution. It does what the notes say and nothing else, it follows the conventions of the code around it, every decision is written down with her own words, and it came with tests for the parts that can be tested without a window.

## What was reviewed

- `notes/contrib/christmas-lights.md` and its screenshot.
- `git diff main...pr-1`: 456 lines in eight files, all under `crates/minecart/src/plugins/` and `notes/contrib/`.
- Against CLAUDE.md, CONTRIBUTING.md, SPEC §9 and §14, and `notes/DECISIONS.md`.
- No game window was opened (the look is Carsen's to judge, and he has seen it).

## Does it merge and pass the gate

| Check | Result |
|---|---|
| The pull request head (`9cb3978`) alone, `scripts\check.ps1` | **Green**: fmt, clippy `-D warnings`, 172 tests passed (51 + 87 + 34), 5 ignored as on main |
| Merge with main at `2ce8706` (after v0.3.0) | **Clean, no conflicts** (the pull request was opened from `8fb1ca5`; main has moved 13 files since, none of them hers) |
| The merged tree plus the review's test, `scripts\check.ps1` (the pre-commit hook) | **Green**, 174 tests passed (commit `d5cb5eb`) |

## The rules it had to meet

| Rule | Verdict |
|---|---|
| `minecart_gen` and `minecart_sim` stay Bevy-free (SPEC §14) | **Untouched.** Every change is in the app crate. |
| December only, and how the date is read | `christmas_lights_on(month)` is a pure function (`christmas.rs:14`), tested for Nov 30, Dec 1, Dec 31, Jan 1 and months 1 to 11. The app reads `chrono::Local::now()` once, when the plugin is built (`christmas.rs:22`). `chrono` with the `clock` feature was already a dependency (the tester notes use it), so **no new dependency**. Outside December the plugin registers no systems and no resource: zero cost. |
| Flat-shaded, no textures | The wire and bulbs are built with `FlatMesh` like everything else on the cart; the bulbs use an emissive `StandardMaterial`, the same way the ragdoll's headlight does (DECISIONS, R4). |
| No lights added | No `PointLight` or `SpotLight`; the string is marked `NotShadowCaster`, so the headlight's shadow pass does not draw it. This matters: SPEC §18 R9 names the lamps' point lights and the headlight shadow as the remaining GPU cost. |
| Nothing clips (the L1 rule) | A test checks every vertex of the string against the real tub mesh and the headlight on all five presets (`cart_model.rs:1288`). |
| Tests, the gate | Three tests came with it; the gate is green. |
| Notes stay out of the relay's files | Only `notes/contrib/` is touched. |
| The website's Notepad | Not changed; it was not an item on the list, so CLAUDE.md does not require it. See "For Carsen" below. |

## Per-frame cost (measured)

Measured with a throwaway test in the worktree (not committed), dev test profile, 200 builds per preset:

| Preset | Bulbs | Triangles in the string | Tub triangles | Build of all six meshes |
|---|---|---|---|---|
| Planked (default) | 32 | 4,032 (wire and sockets 2,176; bulbs 1,856) | 5,378 | 0.56 ms |
| Chunky | 44 | 5,544 | 4,842 | 0.63 ms |
| Low & long | 44 | 5,544 | 7,430 | 0.67 ms |
| Ironbound | 40 | 5,040 | 6,951 | 0.56 ms |

- **Every frame:** one system, `rebuild_lights`, which returns after an `is_changed` check. Nothing is spawned, updated or allocated per frame. The lights ride the tub because they are its children.
- **Entities:** six per cart (the wire, one mesh per colour), so six draw calls per cart. At most four carts wear a string at once (the player, the runaway, and the two tumbling tubs after a ram): 24 draws and about 16,000 triangles in the worst moment, beside a scene of 140,000 to 220,000 (SPEC §18 R9).
- **Materials and meshes:** six of each, made once at start-up and shared by every cart through handles.
- **Mesh builds:** 0.56 ms, at start-up and again only when the cart style changes (F4 or an F2 slider), which is cheaper than the tub's own rebuild in the same frame.

## Findings

None is a bug that a player can meet. Severity: **note** = worth knowing, no action needed; **nit** = small, optional.

1. **note · `christmas.rs:22` · The December-only code ran in no test.** `setup_lights` and `spawn_on` only run when the computer's clock says December, so from January to November a change to the carts could break the string and nobody would see it until the next December. This follows from the "no exceptions" decision, which stands. *Fixed on `pr-1-review` without adding a switch:* a headless test that runs the setup and hangs the string on a stand-in tub in any month (see "What I changed").
2. **note · `christmas.rs:22` · A game left open over midnight keeps the month it started in.** Started on Nov 30, it shows no lights on Dec 1 until restarted; started on Dec 31, it keeps them into January. The notes say so and it matches "checked when the game starts". No change.
3. **note · the release.** v0.3.0 went out tonight without this. Players only get the lights if a release that contains them ships before January 1. Carsen's call.
4. **nit · `christmas.rs:88` · One spare rebuild on the first frame.** A resource counts as "changed" on the frame it is added, so the six meshes are built twice at start-up (0.56 ms, once). The tub does the same thing (`cart.rs:329`). Not worth a change.
5. **nit · `christmas.rs:34, 36` · The number 5 is written out** (`[Handle<Mesh>; 5]`) beside `LIGHT_COLOURS`, which is also five long. A sixth colour would fail to compile rather than misbehave, so it is safe as it is; `LIGHT_COLOURS.len()` would say it once.
6. **nit · `christmas.rs:92` · `Option<Res<CartLights>>` in `rebuild_lights`** is always `Some`, since the system is only registered in December, after the resource is made. Harmless.
7. **nit · `runaway.rs:94` (not hers) · F4 during a chase.** The runaway's tub is built once and does not follow a style change, while the shared string does, so pressing F4 with a runaway on screen leaves its string sized for the new style. A dev key, a rare moment, and the cause is older than this pull request.
8. **nit · `cart_model.rs:1182` · About 128 of the 4,032 triangles can never be seen** (each bulb's top cap sits under its socket). See the next section for why I left it.

## Optimizations considered

| Idea | Saving | Decision |
|---|---|---|
| Drop each bulb's hidden top cap | 128 triangles a cart (3 %) | **Not made.** Too small to be worth a commit to her geometry. |
| Drop the end faces of the wire's little boxes | up to 512 triangles (13 %) | **Not made, not safe.** The swoops meet at a kink of about 56° at each hook, where an end face shows; removing it would open a hole. |
| Four wire pieces per swoop instead of eight | 768 triangles (19 %) | **Not made: hers to decide.** The swoop would stray up to 2.5 mm from its curve instead of 0.6 mm; it changes a shape she approved by eye. |
| One mesh for all bulbs (an unlit material with bright vertex colours) | 6 draws a cart down to 2 | **Not made.** It changes how the bulbs are shaded (no lit base under the glow), which is the look she called "perfect", and 24 draws in the worst moment is not a cost the game can feel. |
| Build the layout once instead of six times a rebuild | 1.5 µs × 5 | Nothing to gain. |

**So: no optimization was worth making.** The contributor already made the ones that count: no real lights, no shadows, one mesh per colour instead of one entity per bulb, shared handles, and nothing at all outside December.

## What I changed (branch `pr-1-review`)

`pr-1-review` = her two commits, a merge of main (`2ce8706`), then:

- **One test**, `the_string_spawns_as_six_children_of_a_tub` (`christmas.rs`, tests): builds a headless app, runs `setup_lights` and `rebuild_lights`, hangs the string on an entity with `spawn_on`, and checks for six children and all six meshes. It runs in every month. It adds no switch and changes no code outside the test module.
- This file.

Nothing was pushed to the contributor's fork or to main, and nothing was merged, closed or commented on GitHub.

## For Carsen

- **To merge with the test:** `git merge pr-1-review` on main (GitHub then shows pull request #1 as merged, since her commits are in it). **To merge as is:** merge `pr-1` or use the button on GitHub.
- **On merge (PROCESS → "Contributions from other people"):** copy her decisions into `notes/DECISIONS.md` as one dated entry, *"from PR #1 by Haley"*.
- **The Notepad:** if you want players to know, a line under IN DEVELOPMENT → "Built, coming in the next release", for example *"In December the carts wear a string of Christmas lights."*
- **A release before January 1** if this year's players should see them (finding 3).

## The gate on the merged branch

`scripts\check.ps1` ran as the pre-commit hook on the merged tree with the new test: **green** (fmt, clippy `-D warnings`, 174 tests passed: 52 + 88 + 34; 5 ignored as on main), commit `d5cb5eb`.
