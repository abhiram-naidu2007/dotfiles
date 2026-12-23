#!/bin/bash
# External monitor layout: desk display extend|monitor|laptop|auto|menu
# Laptop panel = eDP*, external = the first other output (the name changes with the GPU driver).
# The choice goes to `niri msg output` until the config is reloaded; Settings > Displays keeps
# resolution and scale for good. niri cannot mirror, so mirror extends.
outs=$(niri msg -j outputs | jq -r 'keys[]')
int=$(grep -m1 '^eDP' <<<"$outs"); ext=$(grep -v '^eDP' <<<"$outs" | head -1)
mode=${1:-menu}
if [ "$mode" = menu ]; then
  mode=$(printf '%s\n' "󰍹  extend" "󰹑  monitor" "󰌢  laptop" \
    | rofi -dmenu -i -p "󰍹" -mesg "display layout" -theme-str 'window {width: 22em;} listview {lines: 3;}' \
    | awk '{print $NF}')
fi
# auto (at login) stays quiet when there is nothing to arrange
[ -z "$ext" ] && { [ -n "$mode" ] && [ "$mode" != auto ] && notify-send -u low -h string:sound-name:outcome-failure "Display" "No external monitor connected"; exit 0; }
[ -z "$int" ] && { [ "$mode" = laptop ] && exit 0; }
[ "$mode" = auto ] && mode=extend
[ "$mode" = mirror ] && { notify-send -h string:sound-name:outcome-success "Display" "niri cannot mirror; extending instead"; mode=extend; }
case "$mode" in
  extend)  [ -n "$int" ] && niri msg output "$int" on; niri msg output "$ext" on ;;
  monitor) niri msg output "$ext" on; [ -n "$int" ] && niri msg output "$int" off ;;
  laptop)  [ -n "$int" ] && niri msg output "$int" on; niri msg output "$ext" off ;;
esac
