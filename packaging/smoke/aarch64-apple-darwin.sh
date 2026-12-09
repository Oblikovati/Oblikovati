#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-2.0-only
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=packaging/smoke/common.sh
source "$SCRIPT_DIR/common.sh"

INSTALLED="$(cd "$1" && pwd)"
TMP_WORK="$(mktemp -d)"
trap 'rm -rf "$TMP_WORK"' EXIT
cd "$TMP_WORK"

if [[ "$INSTALLED" == *.app ]]; then
  BIN_DIR="$INSTALLED/Contents/MacOS"
  RES_DIR="$INSTALLED/Contents/Resources"
  META_DIR="$INSTALLED/Contents/Resources"
  APPEX_BIN="$INSTALLED/Contents/PlugIns/OblikovatiThumbnailExtension.appex/Contents/MacOS/OblikovatiThumbnailExtension"
  lipo -verify_arch x86_64 arm64 "$BIN_DIR/oblikovati"
  lipo -verify_arch x86_64 arm64 "$BIN_DIR/oblikovati-cli"
else
  BIN_DIR="$INSTALLED/bin"
  RES_DIR="$INSTALLED/share/oblikovati-rust"
  META_DIR="$INSTALLED"
  APPEX_BIN="$INSTALLED/PlugIns/OblikovatiThumbnailExtension.appex/Contents/MacOS/OblikovatiThumbnailExtension"
fi

verify_bundled_resources "$RES_DIR" "$META_DIR"
test -s "$APPEX_BIN" || {
  echo "smoke: missing macOS QuickLook thumbnail extension $APPEX_BIN" >&2
  exit 1
}
verify_cli_and_headless_wire "$BIN_DIR/oblikovati-cli" "$BIN_DIR/oblikovati" "$TMP_WORK"
