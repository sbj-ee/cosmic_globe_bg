#!/usr/bin/env bash
#
# Launch the stock xplanet app as a detached, full-screen flat map.
#
# This is the plain xplanet application in its own window - not the
# cosmic-globe-bg wallpaper pipeline. It uses this repo's xplanet config
# so the night side shows city lights instead of just being dimmed.
#
#   start   (default)  launch it, unless it is already running
#   stop               kill the running instance
#   status             report whether it is running
#
# Note: keeping the window *below* other windows is not possible in a
# COSMIC/Wayland session - xplanet runs under Xwayland and the compositor
# does not honor _NET_WM_STATE_BELOW from those clients. The script tries
# via wmctrl if it happens to be installed, and carries on if it is not.
# For a map that genuinely sits behind everything, use the wallpaper
# route instead: systemctl --user enable --now cosmic-globe-bg.timer

set -euo pipefail

readonly REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly CONFIG="$REPO_DIR/xplanet/cosmic_globe.conf"
readonly LOG="${XDG_CACHE_HOME:-$HOME/.cache}/xplanet-window.log"
readonly FALLBACK_GEOMETRY="1920x1200"

# Seconds between redraws. The day/night terminator moves 0.25 deg per
# minute, so anything under a minute buys nothing visible.
readonly WAIT_SECS=60

# Matches only the instances this script starts, so a hand-run xplanet
# is left alone.
readonly MATCH="xplanet -window .*$CONFIG"

running_pid() {
    pgrep -f -- "$MATCH" 2>/dev/null | head -1
}

# Current output resolution, so the window matches the screen. Falls back
# if cosmic-randr is missing or its output format shifts.
detect_geometry() {
    local mode
    mode=$(cosmic-randr list 2>/dev/null \
        | sed 's/\x1b\[[0-9;]*m//g' \
        | grep -m1 -oE '[0-9]+x[0-9]+ @ [0-9.]+ Hz \(current\)' \
        | grep -oE '^[0-9]+x[0-9]+') || true
    echo "${mode:-$FALLBACK_GEOMETRY}"
}

start() {
    local pid
    pid=$(running_pid) || true
    if [[ -n "$pid" ]]; then
        echo "already running (pid $pid)" >&2
        return 0
    fi

    command -v xplanet >/dev/null \
        || { echo "xplanet not found - sudo apt install xplanet xplanet-images" >&2; return 1; }
    [[ -r "$CONFIG" ]] \
        || { echo "config not readable: $CONFIG" >&2; return 1; }

    local geometry
    geometry=$(detect_geometry)

    # setsid detaches from this shell's session so the window outlives
    # the terminal it was started from.
    setsid nohup xplanet \
        -window \
        -projection rectangular \
        -geometry "$geometry" \
        -wait "$WAIT_SECS" \
        -config "$CONFIG" \
        >"$LOG" 2>&1 </dev/null &
    disown

    # xplanet renders its first frame before mapping the window; give it
    # a moment so a startup failure surfaces here rather than silently.
    sleep 2
    pid=$(running_pid) || true
    if [[ -z "$pid" ]]; then
        echo "xplanet exited immediately - see $LOG" >&2
        return 1
    fi

    try_send_below
    echo "running (pid $pid) at $geometry, redrawing every ${WAIT_SECS}s; log: $LOG"
}

# Best effort only - see the note at the top of this file.
try_send_below() {
    command -v wmctrl >/dev/null || return 0
    DISPLAY="${DISPLAY:-:0}" wmctrl -r "Xplanet" -b add,below 2>/dev/null || true
}

stop() {
    local pid
    pid=$(running_pid) || true
    if [[ -z "$pid" ]]; then
        echo "not running"
        return 0
    fi
    kill "$pid"
    echo "stopped (pid $pid)"
}

status() {
    local pid
    pid=$(running_pid) || true
    if [[ -n "$pid" ]]; then
        echo "running (pid $pid)"
    else
        echo "not running"
        return 1
    fi
}

case "${1:-start}" in
    start)  start ;;
    stop)   stop ;;
    status) status ;;
    *)      echo "usage: $(basename "$0") [start|stop|status]" >&2; exit 2 ;;
esac
