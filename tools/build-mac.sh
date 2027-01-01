#!/bin/bash
# Builds "Macropad Ember.app" for Intel and Apple Silicon and packs it: tools/build-mac.sh [out]
# Needs macOS, the Xcode command line tools and Rust.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-$root/dist}; mkdir -p "$out"; out=$(cd "$out" && pwd)
cd "$root/companion"
export MACOSX_DEPLOYMENT_TARGET=11.0
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
bins=()
for t in x86_64-apple-darwin aarch64-apple-darwin; do
  rustup target add "$t"
  cargo build --release --locked --target "$t"
  bins+=("target/$t/release/macropad9")
done
work=$(mktemp -d); app="$work/Macropad Ember.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$work/icon.iconset"
lipo -create "${bins[@]}" -output "$app/Contents/MacOS/macropad9"
for s in 16 32 128 256 512; do
  sips -z $s $s assets/icon.png --out "$work/icon.iconset/icon_${s}x${s}.png" >/dev/null
  sips -z $((s*2)) $((s*2)) assets/icon.png --out "$work/icon.iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$work/icon.iconset" -o "$app/Contents/Resources/icon.icns"
cat > "$app/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Macropad Ember</string>
<key>CFBundleDisplayName</key><string>Macropad Ember</string>
<key>CFBundleIdentifier</key><string>com.vitaliifl.macropad-ember</string>
<key>CFBundleExecutable</key><string>macropad9</string>
<key>CFBundleIconFile</key><string>icon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>${version%%-*}</string>
<key>CFBundleDevelopmentRegion</key><string>en</string>
<key>CFBundleLocalizations</key><array><string>en</string><string>uk</string></array>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>LSUIElement</key><true/>
<key>NSHighResolutionCapable</key><true/>
<key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict></plist>
P
plutil -lint "$app/Contents/Info.plist"
# There is no paid Apple certificate behind this, but Apple Silicon runs nothing without a signature
codesign --force --sign - "$app"
codesign --verify --strict "$app"
rm -f "$out/MacropadEmber-mac.zip"
ditto -c -k --keepParent "$app" "$out/MacropadEmber-mac.zip"
lipo -archs "$app/Contents/MacOS/macropad9"; ls -l "$out/MacropadEmber-mac.zip"
