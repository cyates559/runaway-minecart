# Minecart

Endless procedural minecart game. Rust + Bevy, Avian 3D for ragdoll physics. Flat-shaded low-poly look, no textures. The design lives in `SPEC.md`.

**This repo is built by a relay of herdr panes. Before doing anything, read `notes/PROCESS.md` and `notes/STATUS.md`.** Every pane gets closed, so anything that should outlive yours (decisions, answers, handoff state) must be written to `notes/` and committed.

- Record user decisions in `notes/DECISIONS.md` and park non-blocking questions in `notes/OPEN_QUESTIONS.md`.
- Keep the generation and simulation code Bevy-free, so it can be tested headlessly (SPEC §14).
- The user play-tests after every round. A round is finished only when the user says so.
