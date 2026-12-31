#!/usr/bin/env bash
# Headless Linux integration test for Carambola.
#
# Runs the application with --smoke-test inside Xvfb and a private D-Bus
# session. The smoke test opens Settings and About, triggers an X11 capture,
# waits for the selection overlay, and exits. This validates startup, window
# creation, X11 capture, overlay rendering, and clean shutdown. It does not
# validate a real Wayland compositor, portals, tray, or native desktop session.
#
# Usage: smoke-test.sh <carambola-binary> [additional arguments...]

set -euo pipefail

if [[ $# -lt 1 ]]; then
    echo "usage: $0 <carambola-binary> [additional arguments...]" >&2
    exit 2
fi

BINARY=$1
shift
if [[ ! -x "$BINARY" ]]; then
    echo "error: binary is not executable: $BINARY" >&2
    exit 1
fi
BINARY=$(readlink -f "$BINARY")

for TOOL in xvfb-run dbus-run-session xdotool timeout; do
    if ! command -v "$TOOL" >/dev/null 2>&1; then
        echo "error: required test tool not found: $TOOL" >&2
        echo "Install xvfb, dbus-x11 (or dbus-run-session), xdotool, and coreutils." >&2
        exit 1
    fi
done

RUNTIME_DIR=$(mktemp -d)
LOG_FILE=$(mktemp)
cleanup() {
    rm -rf "$RUNTIME_DIR" "$LOG_FILE"
}
trap cleanup EXIT
chmod 700 "$RUNTIME_DIR"
export XDG_RUNTIME_DIR=$RUNTIME_DIR

xvfb-run -a -s '-screen 0 1280x800x24' dbus-run-session -- bash -s -- "$BINARY" "$LOG_FILE" "$@" <<'INNER'
set -euo pipefail
BINARY=$1
LOG_FILE=$2
shift 2
export RUST_LOG=info
export APPIMAGE_EXTRACT_AND_RUN=1

timeout --kill-after=5 30 "$BINARY" --smoke-test "$@" >"$LOG_FILE" 2>&1 &
APP_PID=$!
cleanup_app() {
    kill "$APP_PID" 2>/dev/null || true
    wait "$APP_PID" 2>/dev/null || true
}
trap cleanup_app EXIT

sleep 4
WINDOW_NAMES=""
for WINDOW in $(xdotool search --name Carambola 2>/dev/null || true); do
    NAME=$(xdotool getwindowname "$WINDOW" 2>/dev/null || true)
    if [[ -n "$NAME" ]]; then
        WINDOW_NAMES+="$NAME"$'\n'
    fi
done
printf 'Carambola windows found:\n%s' "$WINDOW_NAMES"

for EXPECTED in "Carambola" "Carambola Settings" "About Carambola"; do
    if ! grep -Fxq "$EXPECTED" <<<"$WINDOW_NAMES"; then
        echo "error: expected window was not created: $EXPECTED" >&2
        cat "$LOG_FILE" >&2
        exit 1
    fi
done

if ! wait "$APP_PID"; then
    echo "error: Carambola --smoke-test failed or timed out" >&2
    cat "$LOG_FILE" >&2
    exit 1
fi
trap - EXIT

if ! grep -Fq 'smoke_test.overlay_visible=true' "$LOG_FILE"; then
    echo "error: the capture overlay did not become visible" >&2
    cat "$LOG_FILE" >&2
    exit 1
fi
cat "$LOG_FILE"
INNER

echo "Headless smoke test passed."
