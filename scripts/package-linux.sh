#!/bin/bash
# Build the x86_64 Linux release binary and pack it with the player notes into dist/.
# The Linux twin of package.ps1 and package-macos.sh.
#   scripts/package-linux.sh [vX.Y.Z]   -> dist/runaway-minecart-linux-x64.tar.gz
# Build on the oldest Ubuntu that will do: the binary needs the build machine's glibc or newer
# (the last lines print which). Build packages: g++ pkg-config libx11-dev libasound2-dev
# libudev-dev libwayland-dev libxkbcommon-dev.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
version="${1:-v$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}"
cargo build --release --locked -p minecart

# One folder inside the archive. The game writes its notes and settings beside the binary
# (crates/minecart/src/paths.rs), so it must stay a folder the player can write to.
name="runaway-minecart"
stage="dist/linux/$name"
rm -rf dist/linux
mkdir -p "$stage/assets"
install -m 755 target/release/minecart "$stage/minecart"
strip --strip-unneeded "$stage/minecart"
install -m 644 assets/gamepad_mappings.txt "$stage/assets/"
install -m 644 LICENSE "$stage/"
sed "1s/\$/ $version/" scripts/README-players-linux.txt > "$stage/README.txt"

out="dist/runaway-minecart-linux-x64.tar.gz"
rm -f "$out"
tar --owner=0 --group=0 --numeric-owner -C dist/linux -czf "$out" "$name"
echo "libraries linked:"
objdump -p "$stage/minecart" | sed -n 's/^ *NEEDED */  /p'
echo "newest glibc needed: $(objdump -T "$stage/minecart" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)"
ls -l "$out"
echo "wrote $out"
