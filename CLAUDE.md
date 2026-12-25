# Minecart

Endless procedural minecart game. Rust + Bevy, Avian 3D for ragdoll physics. Flat-shaded low-poly look, no textures. The design lives in `SPEC.md`.

**Working for someone other than Carsen** (a contributor who came from the website, or anyone in a fork): follow `CONTRIBUTING.md`; the relay, the machines and pushing to `main` below are not yours.

**This repo is built by a relay of herdr panes. Before doing anything, read `notes/PROCESS.md` and `notes/STATUS.md`, then the one branch file PROCESS names for your work (Gaia panes, play-testing, releases and the website, contributions).** Every pane gets closed, so anything that should outlive yours (decisions, answers, handoff state) must be written to `notes/` and committed.

- **One pane leads, the `orchestrator`** (user, 2026-12-25): it talks with the user, keeps the plan and gives out the jobs. Every other pane works from its brief and reports to it (PROCESS, "The orchestrator").
- Every change the user asks for is grilled first (`.claude/skills/grill/SKILL.md`; PROCESS → "A round"): questions with recommended answers, decisions written down, then code.
- Record user decisions in `notes/DECISIONS.md` and park non-blocking questions in `notes/OPEN_QUESTIONS.md`.
- Keep the generation and simulation code Bevy-free, so it can be tested headlessly (SPEC §14).
- **What comes next is in `notes/PLAN.md`**: every round that is left, in order.
- **Before any pane is started, ask the user which model and effort level it gets** (PROCESS, rule zero).
- The look of anything new (an obstacle, a prop) is the user's to design in the grill. Nothing is taken from someone else's work.
- The user play-tests after every round. A round is finished only when the user says so.
- The website's **features.txt Notepad** (`site/index.html`: WORKING NOW, IN DEVELOPMENT, PLANNED) is kept current in the same commit as the change: when a commit finishes, drops or changes course on one of its items, update the line (not for every small fix). A finished feature goes to IN DEVELOPMENT under "Built, coming in the next release"; only the release (a `v*` tag) moves lines to WORKING NOW, so WORKING NOW always matches the download. Player words, no dates. Its neighbour **plan.txt** is the player version of `notes/PLAN.md`: change both in the same commit.
