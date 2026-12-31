#!/usr/bin/env bash

# Checks that the application opens its window and keeps running, on a virtual X11 display.
#
#   scripts/check-window.sh COMMAND

set -Eeuo pipefail

readonly COMMAND="${1:?Usage: scripts/check-window.sh COMMAND}"
readonly SECONDS_OPEN=10

# Without WAYLAND_DISPLAY the window opens on the virtual display, not on the user's desktop
status=0
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET LIBGL_ALWAYS_SOFTWARE=1 \
    xvfb-run --auto-servernum timeout "$SECONDS_OPEN" "$COMMAND" || status=$?

# timeout exits with 124 when it had to stop the command
if [[ "$status" -ne 124 ]]; then
    echo "error: $COMMAND ended by itself with status $status" >&2
    exit 1
fi

echo "$COMMAND was still running after $SECONDS_OPEN seconds"
