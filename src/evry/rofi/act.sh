#!/bin/bash
# act.sh ACTION ARG: what the rofi modes do with the chosen row. Edit freely; nothing needs rebuilding.
# Override the path with EVRY_ACT, the terminal with TERMINAL.
term=${TERMINAL:-ghostty}
search="https://www.google.com/search?q="
action=$1 arg=$2
folder() { if [ -d "$arg" ]; then printf %s "$arg"; else dirname "$arg"; fi; }
clip() { wl-copy; }
case "$action" in
  open)   exec evry open "$arg" ;;                          # Enter
  reveal) exec xdg-open "$(folder)" ;;                      # Shift+Enter
  copy)   printf %s "$arg" | clip                           # Ctrl+Y
          notify-send -t 1500 -i edit-copy -h string:sound-name:outcome-success "path copied" "$arg" ;;
  term)   cd "$(folder)" && exec "$term" ;;                 # Ctrl+T
  edit)   exec "$term" -e "${EDITOR:-nvim}" "$arg" ;;       # Ctrl+O
  look)   exec ql "$arg" ;;                                 # Ctrl+I: Quick Look
  calc)   result=${arg##* = }                               # "2^10 = 1024" or a history row
          printf %s "$result" | clip
          if [ "$result" != "$arg" ]; then
            hist="${XDG_STATE_HOME:-$HOME/.local/state}/evry/calc-history"
            mkdir -p "${hist%/*}"
            { grep -vxF -- "$arg" "$hist" 2>/dev/null | tail -n 199; printf '%s\n' "$arg"; } > "$hist.tmp" && mv "$hist.tmp" "$hist"
          fi
          notify-send -t 2000 -i accessories-calculator -h string:sound-name:outcome-success "= $result" "copied" ;;
  web)    if [ -x "$HOME/.config/rofi/scripts/websearch.sh" ]; then
            exec "$HOME/.config/rofi/scripts/websearch.sh" "$arg"
          fi
          exec xdg-open "$search$(jq -rn --arg q "$arg" '$q|@uri')" ;;
esac
