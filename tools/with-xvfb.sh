#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-only
set -eu

# A killed parent (cargo xtask, a CI step, a terminal) must not leave the command and its display
# running: the next run would share them (#4406).
if [ "${OBK_XVFB_PARENT_WATCH:-}" != "$$" ] && command -v setpriv >/dev/null 2>&1; then
    OBK_XVFB_PARENT_WATCH=$$ exec setpriv --pdeathsig TERM "$0" "$@"
fi
unset OBK_XVFB_PARENT_WATCH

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

if [ "$managed" -eq 1 ]; then
    if ! command -v openbox >/dev/null 2>&1 || ! command -v xprop >/dev/null 2>&1; then
        printf '%s\n' 'with-xvfb: --window-manager requires Openbox and xprop' >&2
        exit 1
    fi
fi

if ! command -v Xvfb >/dev/null 2>&1; then
    if [ "$managed" -eq 0 ] && [ "$slots" -eq 1 ] && command -v xvfb-run >/dev/null 2>&1; then
        export OBK_XVFB_SLOTS=1
        start_atspi_session
        status=0
        xvfb-run -a -s "-screen 0 1920x1080x24 -r -noreset" "$@" || status=$?
        cleanup_atspi
        exit "$status"
    fi
    printf '%s\n' 'with-xvfb: xvfb-run is missing; install xvfb and Xvfb' >&2
    exit 1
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
command_group=""
# Nextest needs time to stop its tests, because each one has its own process group.
stop_command() {
    [ -n "$command_group" ] || return 0
    kill -s TERM -- "-$command_group" 2>/dev/null || return 0
    (sleep 15; kill -s KILL -- "-$command_group") >/dev/null 2>&1 &
    killer=$!
    wait "$command_group" 2>/dev/null || :
    kill "$killer" 2>/dev/null || :
    kill -s KILL -- "-$command_group" 2>/dev/null || :
}

run_command() {
    exec 3<&0
    setsid "$@" <&3 3<&- &
    command_group=$!
    status=0
    wait "$command_group" || status=$?
    # A process that the command leaves behind must stop too.
    kill -s TERM -- "-$command_group" 2>/dev/null || :
    command_group=""
}

cleanup() {
    trap - INT TERM HUP
    stop_command
    for pid in $pids; do
        kill "$pid" 2>/dev/null || :
    done
    for pid in $pids; do
        wait "$pid" 2>/dev/null || :
    done
    cleanup_atspi
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

# Two runs that start together must not choose the same display: the lock holds from the search until
# the X servers have their sockets.
display_lock="${TMPDIR:-/tmp}/oblikovati-xvfb-$(id -u).lock"
exec 4>"$display_lock"
if command -v flock >/dev/null 2>&1; then
    flock 4
fi
base="$(find_display_base)"
idx=0
while [ "$idx" -lt "$slots" ]; do
    disp=$((base + idx))
    # A slow frame or a late key release must not repeat a key that a test holds (#4434).
    Xvfb ":${disp}" -r -screen 0 1920x1080x24 -noreset -nolisten tcp >/dev/null 2>&1 4>&- &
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
exec 4>&-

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
if [ "$slots" -gt 1 ] && [ -z "${NEXTEST_PROFILE:-}" ]; then
    export NEXTEST_PROFILE="parallel-display"
fi

run_command "$@"
exit "$status"
