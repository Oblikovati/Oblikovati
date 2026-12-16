#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-only
set -eu

managed=0
slots=1
while [ "$#" -gt 0 ]; do
    case "$1" in
        --window-manager)
            managed=1
            shift
            ;;
        --slots)
            if [ "$#" -lt 2 ]; then
                printf '%s\n' 'with-xvfb: --slots requires a positive integer' >&2
                exit 2
            fi
            slots="$2"
            shift 2
            ;;
        --slots=*)
            slots="${1#--slots=}"
            shift
            ;;
        --)
            shift
            break
            ;;
        *)
            break
            ;;
    esac
done

case "$slots" in
    ''|*[!0-9]*|0)
        printf 'with-xvfb: invalid --slots value %s; expected a positive integer\n' "$slots" >&2
        exit 2
        ;;
esac

if [ "$#" -eq 0 ]; then
    printf '%s\n' 'with-xvfb: expected a command and its arguments' >&2
    exit 2
fi

# Native capture compares the complete 1440x900 window with the X11 drawable.
# The private display has no IBus or Fcitx server from the caller's desktop.
export XMODIFIERS=@im=none
unset WAYLAND_DISPLAY WAYLAND_SOCKET

atspi_pids=""
atspi_run_dir=""
cleanup_atspi() {
    for pid in $atspi_pids; do
        kill "$pid" 2>/dev/null || :
    done
    if [ -n "$atspi_run_dir" ]; then
        rm -rf "$atspi_run_dir" 2>/dev/null || :
    fi
}
find_executable() {
    for candidate in "$@"; do
        if [ -x "$candidate" ]; then
            printf '%s\n' "$candidate"
            return 0
        fi
    done
    return 1
}

start_dbus_session() {
    atspi_run_dir=$(mktemp -d)
    dbus_tmp="${atspi_run_dir}/dbus.addr"
    if ! dbus-daemon --session --fork --print-address=1 --print-pid=3 \
        1>"$dbus_tmp" 3>"${dbus_tmp}.pid" 2>/dev/null; then
        return 1
    fi
    DBUS_SESSION_BUS_ADDRESS=$(cat "$dbus_tmp")
    export DBUS_SESSION_BUS_ADDRESS
    atspi_pids="$atspi_pids $(cat "${dbus_tmp}.pid")"
}

enable_atspi_address() {
    dbus-send --session --print-reply --dest=org.a11y.Bus /org/a11y/bus \
        org.freedesktop.DBus.Properties.Set \
        string:org.a11y.Status string:IsEnabled variant:boolean:true >/dev/null 2>&1 || return 1
    addr_raw=$(dbus-send --session --print-reply --dest=org.a11y.Bus /org/a11y/bus \
        org.a11y.Bus.GetAddress 2>/dev/null | sed -n 's/.*string "\(.*\)"/\1/p' | head -n 1)
    [ -n "$addr_raw" ] || return 1
    AT_SPI_BUS_ADDRESS="$addr_raw"
    export AT_SPI_BUS_ADDRESS
}

wait_for_atspi_address() {
    reg_attempts=0
    while [ "$reg_attempts" -lt 30 ]; do
        if enable_atspi_address; then
            return 0
        fi
        reg_attempts=$((reg_attempts + 1))
        sleep 0.1
    done
    return 1
}

registry_has_owner() {
    dbus-send --bus="$AT_SPI_BUS_ADDRESS" --print-reply \
        --dest=org.freedesktop.DBus /org/freedesktop/DBus \
        org.freedesktop.DBus.NameHasOwner string:org.a11y.atspi.Registry 2>/dev/null \
        | grep -q "boolean true"
}

start_atspi_registry() {
    atspi_reg=$(find_executable /usr/libexec/at-spi2-registryd /usr/lib/at-spi2-core/at-spi2-registryd) || return 0
    "$atspi_reg" --dbus-name=org.a11y.atspi.Registry >/dev/null 2>&1 &
    atspi_pids="$atspi_pids $!"
    own_attempts=0
    while [ "$own_attempts" -lt 20 ]; do
        if registry_has_owner; then
            return 0
        fi
        own_attempts=$((own_attempts + 1))
        sleep 0.1
    done
}

start_atspi_session() {
    # accesskit_unix activates AT-SPI only when org.a11y.Status.IsEnabled is
    # true on the D-Bus session bus. Always spin up an isolated session bus +
    # at-spi-bus-launcher after DISPLAY is exported so headless CI runners
    # (Ubuntu 24.04) expose live AccessKit trees deterministically.
    command -v dbus-daemon >/dev/null 2>&1 || return 0
    command -v dbus-send >/dev/null 2>&1 || return 0
    atspi_launcher=$(find_executable /usr/libexec/at-spi-bus-launcher /usr/lib/at-spi2-core/at-spi-bus-launcher) || return 0
    start_dbus_session || return 0
    XDG_CACHE_HOME="${atspi_run_dir}/cache" XDG_RUNTIME_DIR="${atspi_run_dir}" \
        "$atspi_launcher" --launch-immediately >/dev/null 2>&1 &
    atspi_pids="$atspi_pids $!"
    wait_for_atspi_address || return 0
    start_atspi_registry
}

if [ "$slots" -eq 1 ]; then
    if ! command -v xvfb-run >/dev/null 2>&1; then
        printf '%s\n' 'with-xvfb: xvfb-run is missing; install Xvfb and xauth' >&2
        exit 1
    fi
    if [ "$managed" -eq 1 ]; then
        if ! command -v openbox >/dev/null 2>&1 || ! command -v xprop >/dev/null 2>&1; then
            printf '%s\n' 'with-xvfb: --window-manager requires Openbox and xprop' >&2
            exit 1
        fi
        # Native resize and maximize requests are handled by a window manager.
        status=0
        xvfb-run -a -s '-screen 0 1920x1080x24 -noreset' sh -c '
            set -eu
            openbox --sm-disable &
            wm_pid=$!
            trap "kill \$wm_pid 2>/dev/null || :; wait \$wm_pid 2>/dev/null || :" EXIT
            attempts=0
            until xprop -root _NET_SUPPORTING_WM_CHECK 2>/dev/null | grep -q "window id # 0x[1-9a-fA-F]"; do
                attempts=$((attempts + 1))
                if ! kill -0 "$wm_pid" 2>/dev/null || [ "$attempts" -ge 50 ]; then
                    printf "%s\n" "with-xvfb: Openbox did not become ready" >&2
                    exit 1
                fi
                sleep 0.1
            done
            "$@"
        ' with-xvfb "$@" || status=$?
        exit "$status"
    fi
    status=0
    xvfb-run -a -s '-screen 0 1920x1080x24 -noreset' "$@" || status=$?
    exit "$status"
fi

if ! command -v Xvfb >/dev/null 2>&1; then
    printf '%s\n' 'with-xvfb: Xvfb is missing; install Xvfb' >&2
    exit 1
fi
if [ "$managed" -eq 1 ]; then
    if ! command -v openbox >/dev/null 2>&1 || ! command -v xprop >/dev/null 2>&1; then
        printf '%s\n' 'with-xvfb: --window-manager requires Openbox and xprop' >&2
        exit 1
    fi
fi

find_display_base() {
    candidate="${OBK_XVFB_DISPLAY_BASE:-100}"
    while [ "$candidate" -le 900 ]; do
        busy=0
        idx=0
        while [ "$idx" -lt "$slots" ]; do
            disp=$((candidate + idx))
            if [ -e "/tmp/.X${disp}-lock" ] || [ -e "/tmp/.X11-unix/X${disp}" ]; then
                busy=1
                break
            fi
            idx=$((idx + 1))
        done
        if [ "$busy" -eq 0 ]; then
            printf '%s\n' "$candidate"
            return 0
        fi
        candidate=$((candidate + slots))
    done
    printf '%s\n' 'with-xvfb: unable to allocate contiguous Xvfb display slots' >&2
    exit 1
}

pids=""
cleanup() {
    for pid in $pids; do
        kill "$pid" 2>/dev/null || :
    done
    for pid in $pids; do
        wait "$pid" 2>/dev/null || :
    done
    cleanup_atspi
}
trap cleanup EXIT INT TERM

base="$(find_display_base)"
idx=0
while [ "$idx" -lt "$slots" ]; do
    disp=$((base + idx))
    Xvfb ":${disp}" -screen 0 1920x1080x24 -noreset -nolisten tcp >/dev/null 2>&1 &
    pids="$pids $!"
    idx=$((idx + 1))
done

idx=0
while [ "$idx" -lt "$slots" ]; do
    disp=$((base + idx))
    attempts=0
    until [ -S "/tmp/.X11-unix/X${disp}" ]; do
        attempts=$((attempts + 1))
        if [ "$attempts" -ge 50 ]; then
            printf 'with-xvfb: Xvfb :%s did not become ready\n' "$disp" >&2
            exit 1
        fi
        sleep 0.1
    done
    idx=$((idx + 1))
done

if [ "$managed" -eq 1 ]; then
    idx=0
    while [ "$idx" -lt "$slots" ]; do
        disp=$((base + idx))
        DISPLAY=":${disp}" openbox --sm-disable >/dev/null 2>&1 &
        pids="$pids $!"
        idx=$((idx + 1))
    done
    idx=0
    while [ "$idx" -lt "$slots" ]; do
        disp=$((base + idx))
        attempts=0
        until DISPLAY=":${disp}" xprop -root _NET_SUPPORTING_WM_CHECK 2>/dev/null | grep -q "window id # 0x[1-9a-fA-F]"; do
            attempts=$((attempts + 1))
            if [ "$attempts" -ge 50 ]; then
                printf 'with-xvfb: Openbox on :%s did not become ready\n' "$disp" >&2
                exit 1
            fi
            sleep 0.1
        done
        idx=$((idx + 1))
    done
fi

export DISPLAY=":${base}"
export OBK_XVFB_DISPLAY_BASE="${base}"
export OBK_XVFB_SLOTS="${slots}"
start_atspi_session
if [ -z "${NEXTEST_PROFILE:-}" ]; then
    export NEXTEST_PROFILE="parallel-display"
fi

status=0
"$@" || status=$?
exit "$status"
