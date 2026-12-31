#!/usr/bin/env bash
# Headless X11 shortcut integration test for Carambola.
#
# Starts Carambola inside Xvfb with a private D-Bus session, sends the default
# Ctrl+Shift+S shortcut through XTEST, verifies that the fullscreen capture
# overlay opens, then sends Escape and verifies that the overlay closes while
# the application keeps running. This proves XGrabKey behavior on X11 only; it
# does not prove global shortcut behavior on Wayland or against a real desktop.

set -euo pipefail

if [[ $# -lt 1 ]]; then
    echo "usage: $0 <carambola-binary>" >&2
    exit 2
fi

BINARY=$1
if [[ ! -x "$BINARY" ]]; then
    echo "error: binary is not executable: $BINARY" >&2
    exit 1
fi
BINARY=$(readlink -f "$BINARY")

for TOOL in xvfb-run dbus-run-session xdotool timeout; do
    if ! command -v "$TOOL" >/dev/null 2>&1; then
        echo "error: required test tool not found: $TOOL" >&2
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

xvfb-run -a -s '-screen 0 1280x800x24' dbus-run-session -- bash -s -- "$BINARY" "$LOG_FILE" <<'INNER'
set -euo pipefail
BINARY=$1
LOG_FILE=$2
export RUST_LOG=info
export APPIMAGE_EXTRACT_AND_RUN=1

"$BINARY" >"$LOG_FILE" 2>&1 &
APP_PID=$!
cleanup_app() {
    kill "$APP_PID" 2>/dev/null || true
    wait "$APP_PID" 2>/dev/null || true
}
trap cleanup_app EXIT

sleep 4
CONTROL_COUNT=$((xdotool search --onlyvisible --name '^Carambola$' 2>/dev/null || true) | wc -l)
if [[ "$CONTROL_COUNT" -ne 1 ]]; then
    echo "error: expected exactly one visible Carambola control window before capture, found $CONTROL_COUNT" >&2
    cat "$LOG_FILE" >&2
    exit 1
fi

xdotool key --clearmodifiers ctrl+shift+s
sleep 3
OVERLAY_FOUND=0
for WINDOW in $(xdotool search --onlyvisible --name '^Carambola$' 2>/dev/null || true); do
    GEOMETRY=$(xdotool getwindowgeometry "$WINDOW" 2>/dev/null || true)
    if grep -Fq 'Geometry: 1280x800' <<<"$GEOMETRY"; then
        OVERLAY_FOUND=1
    fi
done
if [[ "$OVERLAY_FOUND" -ne 1 ]]; then
    echo "error: Ctrl+Shift+S did not open the 1280x800 capture overlay on X11" >&2
    cat "$LOG_FILE" >&2
    exit 1
fi

xdotool key Escape
sleep 1
AFTER_COUNT=$((xdotool search --onlyvisible --name '^Carambola$' 2>/dev/null || true) | wc -l)
if [[ "$AFTER_COUNT" -ne 1 ]]; then
    echo "error: Escape did not close the capture overlay (visible windows: $AFTER_COUNT)" >&2
    cat "$LOG_FILE" >&2
    exit 1
fi
if ! kill -0 "$APP_PID" 2>/dev/null; then
    echo "error: Carambola exited after closing the overlay" >&2
    cat "$LOG_FILE" >&2
    exit 1
fi
if ! grep -Fq 'Linux global capture shortcut registered' "$LOG_FILE"; then
    echo "error: shortcut registration was not logged" >&2
    cat "$LOG_FILE" >&2
    exit 1
fi
if ! grep -Fq 'X11 capture completed' "$LOG_FILE"; then
    echo "error: X11 capture was not logged" >&2
    cat "$LOG_FILE" >&2
    exit 1
fi
cat "$LOG_FILE"
INNER

echo "X11 global shortcut test passed."
