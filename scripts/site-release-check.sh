#!/bin/sh
# Is the release the site describes downloadable yet? (RETRO "review-r10" item 7: the release
# commit moved lines to WORKING NOW while the packages built for 40 minutes or more.)
#
#   scripts/site-release-check.sh [<owner/repo>] [<version>]
#
# Prints "deploy" and exits 0 when every download of v<version> exists, prints "hold" and exits
# 1 when one is missing (a release commit whose packages are still building), exits 2 when the
# version cannot be read. The version defaults to the one in Cargo.toml: the release commit
# bumps it in the same commit that moves the Notepad's lines, so "the site of this commit" and
# "the release it lists" are the same question. .github/workflows/pages.yml runs this before
# every deploy; release.yml starts the Pages workflow again once the downloads are up.
repo="${1:-cyates559/runaway-minecart}"
version="${2:-$(sed -n 's/^version = "\(.*\)"/\1/p' "$(dirname "$0")/../Cargo.toml" | head -n 1)}"
if [ -z "$version" ]; then
  echo "site-release-check: no version in Cargo.toml" >&2
  exit 2
fi
for zip in runaway-minecart-windows-x64.zip runaway-minecart-macos.zip runaway-minecart-linux-x64.tar.gz; do
  url="https://github.com/$repo/releases/download/v$version/$zip"
  # -f: a 404 fails; -L: a download redirects to the asset store; -I: headers only.
  if ! curl -sfIL --retry 3 --max-time 30 -o /dev/null "$url"; then
    echo "site-release-check: v$version has no $zip yet" >&2
    echo hold
    exit 1
  fi
done
echo deploy
