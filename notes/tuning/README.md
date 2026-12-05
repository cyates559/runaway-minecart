# Tuning snapshots

`Copy tuning` on the F2 panel writes the live `SimParams` (plus the keyboard ramp) here as `latest.toml` and to the clipboard. When a feel is right mid-run, press it and hand the file to the current pane: the pane moves the numbers into `SimParams::default()` / SPEC §16 and commits both. The file is for humans and panes to read, not for the game to load (the defaults live in code so the headless tests see them).

Decided 2026-12-04: the roll numbers stay **provisional through R8**, when real generated track and the fairness bot exist; `Kinematic` is the easy mode and `Physical` the hard one.
