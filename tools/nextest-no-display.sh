#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-only
# The test runs beside others, thus it must not open a window on a display that they share.
set -eu
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET
exec "$@"
