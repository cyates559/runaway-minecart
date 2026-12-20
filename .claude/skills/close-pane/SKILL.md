---
name: close-pane
description: Close a relay pane and remove its worktree. Use when your job is done and the user has said to close, when you hand your round to a successor, or when the user asks you to clean up a pane you spawned or a leftover worktree.
---

A pane removes its own worktree before it closes (user, 2026-12-19). `scripts\close-pane.ps1` does the closing and the removing; this skill is the order of work around it.

## Closing your own pane

1. **The user has said so.** A round closes on approval, a side pane when the user says it is done.
2. **Leave nothing only in your head.** Your story is in your round file (or `notes/RETRO.md` for a retro pane); your STATUS row is one short line that says where to read.
3. **Commit, then push.** `.\scripts\push.ps1` on main, `.\scripts\push.ps1 -Land` from a worktree's branch.
4. **Tell the user what closes and what goes**: the pane, the folder, the branch, and anything you leave behind for a named reason.
5. **Run `.\scripts\close-pane.ps1`.** It checks that nothing is uncommitted, that every commit of your branch is on main and that main is on zeus; then a helper closes the pane and removes the worktree, its build folder and the branch. The round's folder (`X:\Games\minecart`, which holds main) is never removed: only the pane closes.

When the script refuses, it lists the reasons. Fix each one (commit, land, push) and run it again. `-DryRun` shows what it would do.

## Closing a pane you spawned

`.\scripts\close-pane.ps1 -Agent <name>`, with the same checks. Add `-Abandon` only when its commits are meant to be thrown away (a test agent, a rejected pull request) and the user has said so.

## A leftover worktree with no pane

`git worktree list` against `herdr agent list` shows folders nobody sits in. For each, tell the user its branch, whether the branch is on main (`git merge-base --is-ancestor <branch> main`) and whether anything is uncommitted, and remove it on their word: `git worktree remove <folder>`, then `git branch -d <branch>`. A worktree whose branch is not on main holds work that exists nowhere else: ask before touching it.

## After it ran

`<the clone's .git>\tell\closed.log` records each close: the pane, the folder, the branch. If it says a folder was not removed (a program still held a file in it), remove it by hand once the pane is gone.
