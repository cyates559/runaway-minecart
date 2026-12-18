#!/bin/bash
# Build a universal (arm64 + x86_64) release app and zip it with the player notes into dist/.
# The macOS twin of package.ps1.
#   scripts/package-macos.sh [vX.Y.Z]   -> dist/runaway-minecart-macos.zip
# The app is ad-hoc signed, not notarized: players clear Gatekeeper once (README-players-macos.txt).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
version="${1:-v$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}"
export MACOSX_DEPLOYMENT_TARGET=11.0
rustup target add aarch64-apple-darwin x86_64-apple-darwin
for target in aarch64-apple-darwin x86_64-apple-darwin; do
    cargo build --release -p minecart --target "$target"
done

stage="dist/runaway-minecart-macos"
app="$stage/Runaway Minecart.app"
rm -rf "$stage"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create -output "$app/Contents/MacOS/minecart" \
    target/aarch64-apple-darwin/release/minecart target/x86_64-apple-darwin/release/minecart
# The symbol tables are a third of the binary; the codesign below re-signs what strip invalidates.
strip -x "$app/Contents/MacOS/minecart"
cp assets/gamepad_mappings.txt "$app/Contents/Resources/"
# The app icon (made on Windows by scripts/make-icons.ps1, committed).
cp assets/icon/minecart.icns "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>Runaway Minecart</string>
    <key>CFBundleDisplayName</key><string>Runaway Minecart</string>
    <key>CFBundleIdentifier</key><string>com.runawayminecart.game</string>
    <key>CFBundleExecutable</key><string>minecart</string>
    <key>CFBundleIconFile</key><string>minecart</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleShortVersionString</key><string>${version#v}</string>
    <key>CFBundleVersion</key><string>${version#v}</string>
    <key>LSMinimumSystemVersion</key><string>${MACOSX_DEPLOYMENT_TARGET}</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.games</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --deep --sign - "$app"
cp LICENSE "$stage/"
sed "1s/\$/ $version/" scripts/README-players-macos.txt > "$stage/README.txt"

zip="dist/runaway-minecart-macos.zip"
rm -f "$zip"
ditto -c -k "$stage" "$zip"
lipo -archs "$app/Contents/MacOS/minecart"
echo "wrote $zip"
