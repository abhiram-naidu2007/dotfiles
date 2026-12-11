#!/bin/bash
cls=$1
shift
[ -n "$cls" ] && [ -n "$1" ] || { echo "usage: raise.sh WM_CLASS command [args]"; exit 1; }
[ -n "${NIRI_SOCKET:-}" ] && exec "$HOME/.local/bin/desk" raise "$cls" "$@"
out=$(i3-msg "[class=\"^${cls}$\"] focus" 2>/dev/null)
case $out in *'"success":true'*) exit 0 ;; esac
command -v "$1" >/dev/null || { notify-send -u critical -h string:sound-name:outcome-failure "$cls" "$1 is not installed"; exit 1; }
exec setsid "$@" >/dev/null 2>&1
