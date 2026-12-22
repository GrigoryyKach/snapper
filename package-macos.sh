#!/bin/bash
set -eu
cd "$(dirname "$0")"
if [ "$(uname -s) $(uname -m)" != "Darwin arm64" ]; then
  echo "package-macos.sh needs macOS on Apple Silicon" >&2
  exit 1
fi
version="$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -n 1)"
cargo build --release --locked
project="$PWD"
cd "${CARGO_TARGET_DIR:-target}/release"
app="Snapper.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" Snapper.iconset
cp Snapper "$app/Contents/MacOS/"
for n in 16 32 128 256 512; do
  sips -z "$n" "$n" "$project/assets/icon.png" --out "Snapper.iconset/icon_${n}x${n}.png" >/dev/null
  if [ "$n" -lt 512 ]; then sips -z "$((2*n))" "$((2*n))" "$project/assets/icon.png" --out "Snapper.iconset/icon_${n}x${n}@2x.png" >/dev/null; fi
done
iconutil -c icns Snapper.iconset -o "$app/Contents/Resources/Snapper.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Snapper</string>
<key>CFBundleIdentifier</key><string>local.snapper</string>
<key>CFBundleName</key><string>Snapper</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>$version</string>
<key>CFBundleIconFile</key><string>Snapper.icns</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
codesign --verify --strict "$app"
COPYFILE_DISABLE=1 tar -czf Snapper-macos-arm64.tar.gz "$app"
