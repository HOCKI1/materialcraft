#!/usr/bin/env bash
# Local-only: build MaterialCraft.app for this Mac, fast.
#
# Uses the `verify` profile (no LTO, 16 codegen units) and builds only the GUI for the host
# architecture; no CLI, no universal binary, no DMG, no notarization. The bundle is ad-hoc signed
# and has no console window. For release artifacts use packaging/macos/package.sh.
#
#   packaging/macos/local-app.sh        # -> dist/local/MaterialCraft.app
set -euo pipefail
# shellcheck source=../env.sh
. "$(dirname "${BASH_SOURCE[0]}")/../env.sh"
HERE="$ROOT/packaging/macos"

export MACOSX_DEPLOYMENT_TARGET=11.0
SHORT_VERSION="${VERSION%%-*}"
OUT="$ROOT/dist/local"
APP="$OUT/MaterialCraft.app"

(cd "$ROOT" && cargo build --profile verify --locked -p materialcraft)

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$CARGO_TARGET_DIR/verify/materialcraft" "$APP/Contents/MacOS/MaterialCraft"
cp "$ROOT/assets/app-icon/materialcraft.icns" "$APP/Contents/Resources/MaterialCraft.icns"
sed -e "s/@VERSION@/$VERSION/g" -e "s/@SHORT_VERSION@/$SHORT_VERSION/g" \
  -e "s/@BUILD_SHA@/${MATERIALCRAFT_BUILD_SHA:-unknown}/g" \
  "$HERE/Info.plist.in" >"$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist"
printf 'APPL????' >"$APP/Contents/PkgInfo"
copy_docs "$APP/Contents/Resources"

codesign --force --sign - --timestamp=none "$APP"
codesign --verify --strict --verbose=2 "$APP"
# Refresh Finder's cached icon.
touch "$APP"
echo "==> $APP"
