#!/bin/bash
# look.sh: the look menu (Super+Shift+T) for niri, which has no key modes like i3's "look" mode.
# Only what works under Wayland: the live wallpaper (mathwall) and the desktop cat are X11-only.
S="$HOME/.config/i3/scripts"
pick=$(printf '%s\n' "t  worlds" "n  next world" "a  new math art" "w  showcase" "k  kaomoji" \
  | rofi -dmenu -i -p look -mesg "type the letter, Enter" -theme-str 'window {width: 22em;} listview {lines: 5;}' \
  | awk '{print $1}')
case "$pick" in
  t) if pgrep -x loka >/dev/null; then exec "$HOME/.local/bin/loka-key" worlds; fi
     w=$("$HOME/.local/bin/rice" worlds | rofi -dmenu -i -p world -mesg "now: $("$HOME/.local/bin/rice" world)")
     [ -n "$w" ] && exec "$HOME/.local/bin/rice" world "$w" ;;
  n) exec "$HOME/.local/bin/rice" world next ;;
  a) exec "$HOME/.local/bin/rice" art ;;
  w) exec "$S/showcase.sh" ;;
  k) exec "$S/kaomoji.sh" ;;
esac
