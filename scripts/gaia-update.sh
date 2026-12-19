#!/usr/bin/env bash
# Deliver the current `main` to Gaia (the user's Windows play-test desktop, checkout
# X:\Games\minecart) and build it there, from a pane on Cronus.
#
#   scripts/gaia-update.sh
#
# Gaia's private remote was the zeus share over SMB (now `zeus` over SSH), which a non-interactive SSH session could not read,
# and Windows sshd runs cmd.exe, which breaks git-over-ssh into the checkout; so the commits
# travel as a git bundle over scp and are pulled from the file. The build then runs there.
# Windows locks a running .exe: while a game started with `cargo run` is open the build
# compiles everything but cannot replace target\debug\minecart.exe (os error 5); a game started
# with scripts\play.ps1 runs a copy and does not block it.
set -uo pipefail
host="${GAIA_HOST:-fatbu@10.0.0.102}"
repo='X:\Games\minecart'
bundle="$(mktemp -t minecart-bundle.XXXXXX)"
trap 'rm -f "$bundle"' EXIT
quiet() { grep -v 'post-quantum\|store now\|openssh.com/pq\|NativeCommandError\|CategoryInfo\|FullyQualified\|^\s*$\|^At line\|~~~'; }
if [ -n "$(git status --porcelain)" ]; then
  echo "uncommitted changes on Cronus; commit first" >&2
  exit 1
fi
git bundle create "$bundle" main 2>/dev/null
scp -q -o BatchMode=yes "$bundle" "$host:X:/Games/minecart/target/update.bundle" 2>&1 | quiet
ssh -o BatchMode=yes -o ConnectTimeout=10 "$host" \
  "cd /d $repo && git pull --ff-only target\\update.bundle main && git log --oneline -1 && powershell -NoProfile -Command \"cargo build 2>&1 | Select-Object -Last 4 | Out-String\"" 2>&1 | quiet | tee /dev/stderr | grep -q "Access is denied" \
  && echo "Gaia: compiled, but target\\debug\\minecart.exe is running (started with cargo run) and Windows will not replace it. Ask the user to close it; the next scripts/gaia-update.sh finishes in seconds. Launching with scripts\\play.ps1 avoids this." >&2
true
