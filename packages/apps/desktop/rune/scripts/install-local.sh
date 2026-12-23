#!/usr/bin/env bash
# Build docslite-compass and install the .app into /Applications (or
# ~/Applications), then launch it — the bundled app is what shows the real
# dock icon.
set -euo pipefail

APP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$APP_DIR/scripts/package-app.sh"

# Quit a running instance (debug or bundled) so the bundle can be replaced
# cleanly and the new build is what launches.
osascript -e 'tell application "docslite Compass" to quit' 2>/dev/null || true
pkill -f "docslite-compass" 2>/dev/null || true
sleep 0.5

DEST="/Applications"
if [ ! -w "$DEST" ]; then
  DEST="$HOME/Applications"
  mkdir -p "$DEST"
fi
rm -rf "$DEST/docslite Compass.app"
cp -R "$APP_DIR/target/dist/docslite Compass.app" "$DEST/docslite Compass.app"
xattr -dr com.apple.quarantine "$DEST/docslite Compass.app" 2>/dev/null || true
open "$DEST/docslite Compass.app"
echo "Installed and launched $DEST/docslite Compass.app"
