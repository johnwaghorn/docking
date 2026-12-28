#!/bin/bash
# Build a universal Docking.app and zip it into dist/.
set -euo pipefail

cd "$(dirname "$0")/.."

targets=(aarch64-apple-darwin x86_64-apple-darwin)
# Oldest supported macOS.
export MACOSX_DEPLOYMENT_TARGET="11.0"

version=$(grep -m1 '^version = ' Cargo.toml | cut -d '"' -f2)
app="dist/Docking.app"
zip="Docking-$version-universal.zip"

# Build each architecture.
binaries=()
for target in "${targets[@]}"; do
    cargo build --release --locked --target "$target"
    binaries+=("${CARGO_TARGET_DIR:-target}/$target/release/docking")
done

# Assemble the app.
rm -rf "$app" "dist/$zip" "dist/$zip.sha256"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
# Merge into one universal binary.
lipo -create "${binaries[@]}" -output "$app/Contents/MacOS/docking"
cp LICENSE "$app/Contents/Resources/LICENSE"
# Make the app icon.
iconset="$(mktemp -d)/AppIcon.iconset"
mkdir "$iconset"
for size in 16 32 128 256 512; do
    sips -z $size $size packaging/icon.png --out "$iconset/icon_${size}x${size}.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) packaging/icon.png --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/AppIcon.icns"
rm -r "$(dirname "$iconset")"
# Fill in the Info.plist template.
sed -e "s/@VERSION@/$version/g" -e "s/@MIN_MACOS@/$MACOSX_DEPLOYMENT_TARGET/g" \
    packaging/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

# Ad-hoc sign (not notarised, so Gatekeeper warns).
codesign --force --sign - "$app"
codesign --verify --strict "$app"

# Zip and checksum.
cd dist
ditto -c -k --keepParent Docking.app "$zip"
shasum -a 256 "$zip" > "$zip.sha256"
echo "Built dist/$zip"
