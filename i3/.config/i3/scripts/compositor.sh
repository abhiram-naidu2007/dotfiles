#!/bin/bash
# compositor.sh            restart picom with the current mood
# compositor.sh run        what picom.service runs
# compositor.sh full-redraw on|off
#                          redraw the whole screen each frame (no damage tracking): slower, but a
#                          safe way out if a program ever shows stale content. Kept across restarts.
FLAG="${XDG_STATE_HOME:-$HOME/.local/state}/rice/picom-full-redraw"
case "${1:-}" in
  run)
    . "$HOME/.cache/theme/colors.sh" 2>/dev/null
    full=(); [ -e "$FLAG" ] && full=(--no-use-damage)
    exec picom --shadow-opacity "${shadow_opacity:-0.42}" ${picom_shader:+--window-shader-fg "$picom_shader"} "${full[@]}" ;;
  full-redraw)
    case "${2:-}" in
      on)  mkdir -p "${FLAG%/*}" && : > "$FLAG" ;;
      off) rm -f "$FLAG" ;;
      *)   if [ -e "$FLAG" ]; then echo "full redraw: on"; else echo "full redraw: off (damage tracking)"; fi; exit 0 ;;
    esac ;;
  "") ;;
  *) echo "usage: compositor.sh [run | full-redraw on|off]" >&2; exit 2 ;;
esac
exec systemctl --user restart picom.service
