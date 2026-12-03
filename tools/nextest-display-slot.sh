#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-only
set -eu

slot="${NEXTEST_TEST_GROUP_SLOT:-${NEXTEST_TEST_GLOBAL_SLOT:-}}"
if [ -n "${OBK_XVFB_DISPLAY_BASE:-}" ] && [ -n "${OBK_XVFB_SLOTS:-}" ] && [ -n "$slot" ]; then
    offset=$((slot % OBK_XVFB_SLOTS))
    export DISPLAY=":$((OBK_XVFB_DISPLAY_BASE + offset))"
fi
exec "$@"
