# env-gate: builds and test runs take turns, then a quicker test run

Side pane, started 2026-12-25 (Opus 5.6, high effort). The brief: `night-panes.md`, "env-gate".

## Where it stands (2026-12-25, 22:00: the pane closes)

- **On main and at work:** the turns, the shared libraries, the quicker test run, the step back for the user's ride (seen with their real rides), programs started by hand last while a turn is held. Nothing half done.
- **Open, asked for by `impl-mine-2` at 09:31, not begun:** the test run back under 400 s. It took 1,048 s at 09:18 and 451 to 517 s in the four runs since (425 to 430 tests, 4,659 to 5,147 s of processor time). No owner has been written to. The idea: the same check on two places in the gate, the wide count over many on zeus, by hand.
- **The ten dearest tests** (seconds of processor time, run of 21:41, 5,147 in all): `faults::no_timber_fault_on_any_lap` 504, `faults::no_timber_fault_in_a_mine` 354, `place_lap a_place_lies_under_the_lap_that_rides_it` 321, `place::tests::mine_two_keeps_to_the_budget_on_every_way` 249, `roam::tests::nodes_and_links_come_from_the_seed_and_the_place_alone` 209, `place::tests::mine_two_keeps_to_the_budget_wherever_the_rider_looks` 206, `place::tests::mine_one_keeps_to_the_budget_on_every_way` 205, `mine_ride mine_two_is_ridden_from_place_to_place` 200, `faults::places::no_timber_fault_in_a_place` 187, `place::tests::mine_one_keeps_to_the_budget_wherever_the_rider_looks` 167. Every full run writes the list anew to `X:\Games\minecart\.git\gate\test-cpu.txt`, and its own line to `test-runs.txt` beside it.
- **The slow landing of 09:18** had about as many tests as the run of 10:05 (424 and 425) and took more than twice as long, so most of it was probably the programs running beside it; its processor time was not recorded, so that is not proved.
- **Not measured:** 8 compile jobs against 4 (five builds in a row, for a quiet hour). **The user's to decide:** a page file on X:, and the virus scanner leaving the build folders out.

## 1. Turns (built 2026-12-25)

At 00:54 the PC ran out of memory with several panes compiling the game at once, so this grew from "one landing at a time" to two turns that all worktrees share (`scripts/gate-lock.ps1`):

- **build**: compiling the game's own crate. `scripts/cargo.ps1` takes it for a pane's command, `check.ps1` for its clippy and for compiling the tests. It also waits for free memory (section 2) and limits cargo to 4 jobs. The first limit, 14 GB, was more than this PC ever has free, and runs that already waited kept the number they started with: the queue stood still twice, 26 minutes in all. Now a waiting run reads the limit again, gives the turn back after two minutes, and `-Show` says that it waits for memory.
- **tests**: a full run of the gate. `push.ps1` holds it from before the last rebase until both remotes have the commits, so what was tested is what lands.

How to use it: `notes/PROCESS-gaia.md`, "Building".

**Chosen without the user:**
- The lock is an open file, not a file somebody deletes: Windows closes it when a run ends, killed or not. First come, first served.
- A landing without Rust changes does not wait. If one lands during another pane's tests, that pane goes on top of it and does not test again; before, its push would have failed after ten minutes of tests.
- zeus is pushed before `main` in `X:\Games\minecart` moves, so a refused push leaves that folder as it was.

**Tried** in a throwaway clone with two fake remotes and a tiny crate: two Rust landings and one of notes at once, a landing whose test fails (nothing pushed, turn given back), the holder killed, a waiting run killed, exit codes through `cargo.ps1`.

**Known:** killing `cargo.ps1` or `push.ps1` frees the turn even if a compiler it started lives on for a moment.

## 2. Memory of a build (measured and built 2026-12-25)

A build of the game claimed 6.4 GB with 4 jobs as with 12, and linking it another 5.2. It hardly used them: the compiler opens every library file (5.5 GB, three quarters of it debug information), and Windows counts an opened file in full against its limit of 37.7 GB, although 17 GB of the real memory stood empty. The linker wrote a debug file of 1.6 GB each time.

- **The libraries carry no debug information any more** (`Cargo.toml`, `[profile.dev.package."*"]`): 1.4 GB. Our own three crates keep theirs.
- **They are compiled once for all folders** (`scripts/shared-libs.ps1`): publishing takes 14 s, taking them into a folder 12 s, and in a fresh worktree cargo then compiled none (15 min 47 s before).

What a pane loses: function names of the libraries in a backtrace. Nothing here used them.

| | before | now |
|---|---|---|
| claimed while building the game | 6.5 GB, and 5.2 for linking | 2.9 GB together |
| claimed while compiling every test | over 12 GB (not measured: two such compilers) | 3.3 GB |
| the debug file of the game | 1.8 GB | 165 MB |

So a build now waits for 5 GB of free memory, and **a second one runs beside it when 7 are free** (8 at first, which kept the place shut with 7.4 free and nine waiting; with two builds and a landing at once 5.8 stayed free at the least, watched for 40 seconds). A folder not yet on this main keeps the old limits.

**For the user, not urgent:** the limit that ran out is memory plus page file. The page file lies on C:, which is full, so it cannot grow. One on X: (460 GB free, 16 GB would do) ends "out of memory" for good. It is a Windows setting (System, Advanced, Performance, Virtual memory), so it was left alone. And the virus scanner reads every program a build writes: a fresh test program once started 17 s late. Leaving `X:\Games\minecart*` out of its scan would be quicker; also yours to decide.

## 3. A quicker test run

`cargo test` runs the 27 test programs one after another, and several hold a single long test, during which most of the processor stands idle. `scripts/run-tests.ps1` runs every test in a process of its own, side by side, the longest first; `check.ps1` uses it.

| the same 343 tests, 2026-12-25 | seconds |
|---|---|
| `cargo test --workspace` | 389 |
| side by side, 10 at once | 248 |

- **Nothing is tested less:** the same 343 tests (cargo lists 356, 13 of them are marked to be left out), the same seeds and limits, the doc tests by cargo as before.
- **Seen to fail:** a wrong assertion and a test that kills its program were planted among the tests; both stopped the run with their names and messages.
- **Where the time goes** (2,640 s of processor time in all, so 220 s is the least 12 threads can do): the two hunts for faulty timber (`plugins/faults.rs`) 815 s, the tracks' lattice 960 s, rock in the ties 207 s, one test of `roam` 210 s; 298 of the tests take 73 s together. To get well below that, those would have to do less work for the same answer; that is for whoever owns them.
- **Tried and dropped:** compiling `minecart_gen` in 16 pieces or in one, in place of up to 256. The tests take the same time to the second, and one piece takes 386 s to build in place of 114.

- **In a real landing** (`impl-camera`, 03:39): 355 tests in 284 s with other builds beside it, 10.5 minutes for the whole landing. Compiling and waiting are now the larger half.
- **Not measured:** whether 8 compile jobs in place of 4 shorten a build, now that memory allows it (`BuildJobs` in `limits.txt`). It takes five builds one after another, and nine panes were waiting; worth doing on a quiet hour.

## 4. A new worktree with a finished build

`notes/spawn-on-gaia.ps1` puts the compiled libraries into the worktree it makes (about 15 seconds), so the first build there compiles our three crates only.

## 5. A kickoff that stands unsent

Twice herdr accepted a kickoff that then stood in the new pane's input line. `spawn-on-gaia.ps1` now looks whether the agent begins (`Confirm-Prompt` in `scripts/herdr-lib.ps1`), presses Enter once when nothing but its own text stands there, and otherwise says NOT STARTED and why. Tried on real screens and with a made-up herdr. **Not yet with a real new pane:** that needs the user's word on model and effort, so the next real start shows it.

## 6. While the user rides

Asked for by `impl-mine-2` (07:55): the user may sit down any time while fourteen panes work. While their game runs, nobody gets a new turn, and what is already running steps back to the lowest priority: the runs that hold a turn, with everything they start, and the counting and picture programs under `X:\Games\minecart*\target`. Afterwards everything gets back the priority it had. Nothing is stopped.

- **The user's game is not called `minecart.exe`:** the shortcuts start a copy, `target\play\minecart-<n>.exe`. Both names count, without `--hidden`. A rule that knew only `minecart.exe` would have slowed the user's own game, as a program under `target`.
- **How:** `scripts/gate-watch.ps1`, one hidden process for all folders, started by whoever is at the gate, gone ten minutes after the last one. It writes down what it slows before it does so; if it is killed, the next one puts everything back.
- **Seen to work** in a throwaway clone with made-up programs, the PC at full load: slowed within 1.6 s, back 1 s after the end, a game of 3 s the same; after the watcher was killed in a ride, all back 16 s after the next run came to the gate. A run that waits for memory gives its turn back when a ride begins. Then once at the real gate, with a made-up game of nine seconds: 14 programs of two builds and two picture programs slowed, none of them still slow four seconds after it.
- **Not covered:** `cargo` outside the turns (`-p minecart_gen`); programs started by hand while nobody has been at the gate for ten minutes; the graphics card, where a picture program still takes its share (the priority is the processor's only); a folder not yet on this main hands out turns as before.
- **The first real ride** (09:31): 27 programs stepped back, the build that wanted a turn waited, the game kept its own priority.

## 7. Who goes first on a full PC

`impl-mine-2`, 08:33: a landing's tests at normal priority had all twelve threads, and a small command of another pane took 97 s. Now small commands come first, then whatever holds a turn (below normal), then what panes started by hand (the lowest, while anybody holds a turn; decided by `impl-mine-2`, 09:31). `scripts/gate-watch.ps1` does the last part, as for a ride.

- **Small commands** beside ten running tests: 0.2 s nearly always, 1.2 at the most.
- **Why the programs started by hand had to go last:** below normal but equal to them, `impl-mine-3`'s landing took 31 minutes (tests 1,048 s). While the next landing compiled, they often had nearly the whole processor and it had 0.3 to 2 cores.
- **The other half is the tests themselves:** at least six heavy ones came in after 02:57. Each full run now writes its length and its processor time to `X:\Games\minecart\.git\gate\test-runs.txt`.
- **Seen to work** with made-up programs in a throwaway clone: a turn held, a ride in the middle of it, the ride over, the turn over; each program had the right priority within two seconds, a landing's own tests were spared, and a newer version of the script took over by itself.
