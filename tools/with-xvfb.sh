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
atspi_reg=""
cleanup_atspi() {
    for pid in $atspi_pids; do
        kill "$pid" 2>/dev/null || :
    done
}
start_atspi_registry() {
    if [ -z "${AT_SPI_BUS_ADDRESS:-}" ] || [ -z "$atspi_reg" ]; then
        return 0
    fi
    # at-spi2-registryd on Ubuntu 24.04 (2.52) opens $DISPLAY on startup, so it
    # must launch only after Xvfb is ready and DISPLAY is exported.
    "$atspi_reg" --dbus-name=org.a11y.atspi.Registry >/dev/null 2>&1 &
    atspi_reg_pid=$!
    atspi_pids="$atspi_pids $atspi_reg_pid"
    if command -v dbus-send >/dev/null 2>&1; then
        reg_attempts=0
        while [ "$reg_attempts" -lt 20 ]; do
            if dbus-send --bus="$AT_SPI_BUS_ADDRESS" --print-reply \
                --dest=org.freedesktop.DBus /org/freedesktop/DBus \
                org.freedesktop.DBus.NameHasOwner string:org.a11y.atspi.Registry 2>/dev/null \
                | grep -q "boolean true"; then
                return 0
            fi
            reg_attempts=$((reg_attempts + 1))
            sleep 0.1
        done
    else
        sleep 0.2
    fi
}
if [ -z "${DBUS_SESSION_BUS_ADDRESS:-}" ] && command -v dbus-daemon >/dev/null 2>&1; then
    dbus_tmp=$(mktemp)
    if dbus-daemon --session --fork --print-address=1 --print-pid=3 1>"$dbus_tmp" 3>"${dbus_tmp}.pid" 2>/dev/null; then
        DBUS_SESSION_BUS_ADDRESS=$(cat "$dbus_tmp")
        export DBUS_SESSION_BUS_ADDRESS
        atspi_pids="$(cat "${dbus_tmp}.pid")"
    fi
    rm -f "$dbus_tmp" "${dbus_tmp}.pid"
fi
atspi_conf=""
for conf_candidate in /usr/share/defaults/at-spi2/accessibility.conf /etc/at-spi2/accessibility.conf; do
    if [ -f "$conf_candidate" ]; then
        atspi_conf="$conf_candidate"
        break
    fi
done
if [ -z "${AT_SPI_BUS_ADDRESS:-}" ] && [ -n "$atspi_conf" ] && command -v dbus-daemon >/dev/null 2>&1; then
    for candidate in /usr/libexec/at-spi2-registryd /usr/lib/at-spi2-core/at-spi2-registryd; do
        if [ -x "$candidate" ]; then
            atspi_reg="$candidate"
            break
        fi
    done
    if [ -n "$atspi_reg" ]; then
        atspi_tmp=$(mktemp)
        if dbus-daemon --config-file="$atspi_conf" --fork --print-address=1 --print-pid=3 1>"$atspi_tmp" 3>"${atspi_tmp}.pid" 2>/dev/null; then
            AT_SPI_BUS_ADDRESS=$(cat "$atspi_tmp")
            export AT_SPI_BUS_ADDRESS
            atspi_pids="$atspi_pids $(cat "${atspi_tmp}.pid")"
        fi
        rm -f "$atspi_tmp" "${atspi_tmp}.pid"
    fi
fi

if [ "$slots" -eq 1 ]; then
    trap cleanup_atspi EXIT HUP INT TERM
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
        OBK_ATSPI_REG="$atspi_reg" xvfb-run -a -s '-screen 0 1920x1080x24 -noreset' sh -c '
            set -eu
            openbox --sm-disable &
            wm_pid=$!
            reg_pid=""
            trap "kill \$wm_pid \$reg_pid 2>/dev/null || :; wait \$wm_pid 2>/dev/null || :" EXIT
            attempts=0
            until xprop -root _NET_SUPPORTING_WM_CHECK 2>/dev/null | grep -q "window id # 0x[1-9a-fA-F]"; do
                attempts=$((attempts + 1))
                if ! kill -0 "$wm_pid" 2>/dev/null || [ "$attempts" -ge 50 ]; then
                    printf "%s\n" "with-xvfb: Openbox did not become ready" >&2
                    exit 1
                fi
                sleep 0.1
            done
            if [ -n "${AT_SPI_BUS_ADDRESS:-}" ] && [ -n "${OBK_ATSPI_REG:-}" ]; then
                "$OBK_ATSPI_REG" --dbus-name=org.a11y.atspi.Registry >/dev/null 2>&1 &
                reg_pid=$!
                sleep 0.2
            fi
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
start_atspi_registry
if [ -z "${NEXTEST_PROFILE:-}" ]; then
    export NEXTEST_PROFILE="parallel-display"
fi

status=0
"$@" || status=$?
exit "$status"
