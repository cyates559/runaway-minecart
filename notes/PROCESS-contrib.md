# Contributions from other people

For a pane asked to review a pull request or take on an idea. The index is `notes/PROCESS.md`. (A contributor's own Claude follows `CONTRIBUTING.md`, not this file.)

People other than the user add side features and suggestions (user, 2026-12-18). The website's **Contribute** wizard sends them to `CONTRIBUTING.md` with one line to type. Two paths:

- **A pull request**, from Claude Code: the contributor is grilled and decides, exactly as the user is here. Their decisions go in `notes/contrib/<branch>.md` (never in DECISIONS, STATUS or the rounds, so pull requests never collide with the relay), with their play-test notes and a few shrunk screenshots in `notes/contrib/<branch>/`.
- **An idea**, from a Claude chat (no file access): the same grilling, ending in a GitHub issue they post.

## Reviewing a pull request (the user's way)

The user reads it, has a pane review it, plays it, and decides.

1. The review pane gets its own worktree: `git fetch github pull/<n>/head:pr-<n>`, then spawn with `-Worktree X:\Games\minecart-pr-<n> -Branch pr-<n>` (or `git worktree add ..\minecart-pr-<n> pr-<n>` by hand).
2. It reads `notes/contrib/<branch>.md` and reviews the diff against CLAUDE.md, SPEC and DECISIONS: Bevy-free generation and simulation, tests, the gate, the look.
3. It builds the branch and tells the user how to play it: `.\scripts\play.ps1` run from that worktree launches a copy of that worktree's build.
4. **Never merge without the user's word.** On merge, the pane copies the contributor's decisions into `notes/DECISIONS.md` as one dated entry (*"from PR #n by <name>"*) and, if the change finished a features-list item, updates the website's Notepad as CLAUDE.md says.

An idea from an issue the user takes on is grilled with the user like any change, quoting the issue.
