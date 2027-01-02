#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-only
set -eu

slot="${NEXTEST_TEST_GROUP_SLOT:-${NEXTEST_TEST_GLOBAL_SLOT:-}}"
if [ -n "${OBK_XVFB_DISPLAY_BASE:-}" ] && [ -n "${OBK_XVFB_SLOTS:-}" ] && [ -n "$slot" ]; then
    offset=$((slot % OBK_XVFB_SLOTS))
    number=$((OBK_XVFB_DISPLAY_BASE + offset))
    export DISPLAY=":$number"
    # A test group can have more slots than this computer has displays. The test then waits for its
    # display, because two windows on one display take the focus from each other (#4405).
    if command -v flock >/dev/null 2>&1; then
        # --close: a process that the test leaves behind must not hold the display.
        exec flock --close "${TMPDIR:-/tmp}/oblikovati-display-$number.lock" "$@"
    fi
fi
exec "$@"
