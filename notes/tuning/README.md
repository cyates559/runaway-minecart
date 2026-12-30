# Tuning snapshots

`Copy tuning` on the F2 panel writes the live values here as `latest.toml` and to the clipboard: the ride, the cart, the old mine's settings, and at the end the camera and the picture. When a feel is right mid-run, press it and hand the file to the current pane: the pane moves the numbers into `SimParams::default()` / SPEC §16 and commits both. The game starts with the defaults, which live in code so the headless tests see them; only the panel's `Load my last copy` reads `latest.toml` back. A value the file lacks is then as the game started, and easy or hard stays as it is.

Decided 2026-12-04: the roll numbers stay **provisional through R8**, when real generated track and the fairness bot exist; `Kinematic` is the easy mode and `Physical` the hard one.
