# Runaway Minecart

An endless procedural minecart ride through faceted rock. Lean into the bends, hold your speed over the gaps, pick a branch when the rails fork, and try not to end up as a ragdoll.

Rust + [Bevy](https://bevy.org), Avian 3D for the ragdoll physics, a flat-shaded low-poly look with no textures. The track, the tunnels and the hazards are generated from a seed; the same seed is the same ride every time.

## Play

Download the latest Windows build from the [Releases page](https://github.com/cyates559/runaway-minecart/releases/latest), unzip it anywhere, and run `minecart.exe`. Windows SmartScreen will warn that the exe is unsigned: choose **More info → Run anyway**.

| Keyboard | Pad | |
|---|---|---|
| A / D | stick, d-pad | lean |
| S / Space | LT | brake |
| R | Y | the same ride again (when paused or crashed) |
| N | X | a new ride in another mine (when paused, or on the score card) |
| Esc | Start | pause; easy or hard is chosen there |
| F8 | Back | flag a moment: a screenshot and the state go to `notes\playtest\` beside the exe |
| F1 | | player HUD (speed, distance) ↔ dev HUD (the full readout); remembered |
| F11 | pause menu → Display | window / fullscreen windowed / fullscreen (remembered) |
| | pause menu → Settings... | screen resolution: the ride drawn at 50 to 100 % of the screen and stretched, also in fullscreen (remembered) |
| F12 | | screenshot |
| F2 | | tuning panel |

Flags: `minecart.exe --seed 18`, `--window 1280x720`, `--fullscreen`; the rest are listed at the top of `crates/minecart/src/main.rs`.

## Build

```
cargo run --release
```

Stable Rust (see `rust-toolchain.toml`). `cargo test --workspace` runs the generation and simulation tests headlessly; `scripts\package.ps1` builds the release zip into `dist\`.

The design lives in `SPEC.md`; the development notes in `notes/`.

## License

0BSD (do what you like, no attribution required), see `LICENSE`.
