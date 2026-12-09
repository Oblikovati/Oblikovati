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
verify_cli_and_headless_wire "$INSTALLED/bin/oblikovati-cli" "$INSTALLED/bin/oblikovati" "$TMP_WORK"

# Verify Linux #4288 thumbnailer binary (exit 2 = valid schema-3 package without embedded preview).
set +e
"$INSTALLED/bin/oblikovati-thumbnailer" --size 128 "$TMP_WORK/smoke-part.opd" "$TMP_WORK/no-preview.png"
THUMB_RC=$?
set -e
if [ "$THUMB_RC" -ne 0 ] && [ "$THUMB_RC" -ne 2 ]; then
  echo "smoke: oblikovati-thumbnailer failed with unexpected exit code $THUMB_RC" >&2
  exit 1
fi

# Verify live X11/Xvfb + Vulkan desktop window startup and GuiFrameEngine frame rendering.
OBLIKOVATI_DISABLE_AUTO_UPDATE=1 "$INSTALLED/bin/oblikovati" --frames 2 "$TMP_WORK/smoke-part.opd"
