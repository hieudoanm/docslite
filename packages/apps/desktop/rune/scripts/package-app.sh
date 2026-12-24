#!/usr/bin/env bash
# Build docslite-compass and stage a macOS .app bundle so it gets a real dock
# icon and LaunchServices identity (a bare `cargo run` binary shows the
# generic icon). Native architecture only — this is the local-dev packager.
#
#   ./scripts/package-app.sh           # stage target/dist/Docslite Desktop.app
set -euo pipefail

APP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REPO_ROOT="$(cd "$APP_DIR/../../../.." && pwd)"
DIST="$APP_DIR/target/dist"
APP="$DIST/Docslite Desktop.app"
ICON_SVG="$REPO_ROOT/assets/branding/svg/logo.svg"
ICONSET="$DIST/docslite-compass.iconset"

cd "$APP_DIR"
cargo build --release

# Render the brand mark at every icns slot size from the canonical SVG.
rm -rf "$ICONSET"
mkdir -p "$ICONSET"
for size in 16 32 128 256 512; do
  rsvg-convert -w "$size" -h "$size" "$ICON_SVG" -o "$ICONSET/icon_${size}x${size}.png"
  rsvg-convert -w "$((size * 2))" -h "$((size * 2))" "$ICON_SVG" -o "$ICONSET/icon_${size}x${size}@2x.png"
done
ICON_ICNS="$DIST/docslite-compass.icns"
iconutil -c icns "$ICONSET" -o "$ICON_ICNS"

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$APP_DIR/target/release/docslite-compass" "$APP/Contents/MacOS/docslite-compass"
cp "$ICON_ICNS" "$APP/Contents/Resources/docslite-compass.icns"
chmod +x "$APP/Contents/MacOS/docslite-compass"

cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleDisplayName</key><string>Docslite Desktop</string>
  <key>CFBundleExecutable</key><string>docslite-compass</string>
  <key>CFBundleIdentifier</key><string>io.github.hieudoanm.docslite.compass</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleIconFile</key><string>docslite-compass</string>
  <key>CFBundleName</key><string>Docslite Desktop</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.0.1</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>docslite database</string>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>LSHandlerRank</key><string>Owner</string>
      <key>LSItemContentTypes</key>
      <array>
        <string>public.json</string>
        <string>public.data</string>
      </array>
      <key>CFBundleTypeExtensions</key>
      <array>
        <string>docslite</string>
        <string>json</string>
      </array>
    </dict>
  </array>
</dict>
</plist>
PLIST
printf 'APPL????' > "$APP/Contents/PkgInfo"

codesign --force --sign - "$APP"

# DMG: the app plus an /Applications symlink for drag-install, compressed UDZO.
case "$(uname -m)" in
  arm64)  ARCH="arm64" ;;
  x86_64) ARCH="x86_64" ;;
  *)      ARCH="$(uname -m)" ;;
esac
DMG="$DIST/docslite-compass-macos-$ARCH.dmg"
STAGING="$DIST/dmg-staging-$ARCH"
rm -rf "$DMG" "$DMG.sha256" "$STAGING"
mkdir -p "$STAGING"
cp -R "$APP" "$STAGING/Docslite Desktop.app"
ln -sf /Applications "$STAGING/Applications"
hdiutil create \
  -volname "Docslite Desktop" \
  -srcfolder "$STAGING" \
  -ov -format UDZO \
  "$DMG"
rm -rf "$STAGING"
shasum -a 256 "$DMG" | sed "s|$DIST/||" > "$DMG.sha256"

echo "Wrote $APP"
echo "Wrote $DMG"
