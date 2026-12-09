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

verify_bundled_resources "$INSTALLED/share/oblikovati-rust" "$INSTALLED"
test -s "$INSTALLED/bin/oblikovati_thumbnailer.dll" || {
  echo "smoke: missing Windows ARM64 COM thumbnailer $INSTALLED/bin/oblikovati_thumbnailer.dll" >&2
  exit 1
}
verify_cli_and_headless_wire "$INSTALLED/bin/oblikovati-cli.exe" "$INSTALLED/bin/oblikovati.exe" "$TMP_WORK"
