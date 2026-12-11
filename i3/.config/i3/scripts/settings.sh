#!/bin/bash
# Quick settings menu (Super+I).
if [ -n "${NIRI_SOCKET:-}" ]; then
  display_cmd="$HOME/.config/i3/scripts/display.sh menu"
  cfg_cmd="ghostty -e nvim ~/dotfiles/niri/.config/niri/config.kdl"
  cfg_label="󰆍  Open niri config"
else
  display_cmd="arandr"
  cfg_cmd="ghostty -e nvim ~/dotfiles/i3/.config/i3/config"
  cfg_label="󰆍  Open i3 config"
fi
declare -A CMD=(
  ["󰍹  Display"]="$display_cmd"
  ["󰕾  Sound"]="pavucontrol"
  ["󰖩  Wi-Fi networks"]="$HOME/.config/i3/scripts/wifi.sh"
  ["󰖩  Saved connections"]="nm-connection-editor"
  ["󰒓  All settings (XFCE)"]="xfce4-settings-manager"
  ["󰂯  Bluetooth"]="blueman-manager"
  ["$cfg_label"]="$cfg_cmd"
  ["󰸉  Mood and wallpaper"]="$HOME/.local/bin/rice menu"
  ["󰑓  Re-theme from wallpaper"]="$HOME/.local/bin/rice apply"
)
choice=$(printf '%s\n' "${!CMD[@]}" | sort | rofi -dmenu -i -p "󰒓" -mesg "quick settings" -theme-str 'window {width: 26em;} listview {lines: 9;}')
[ -n "$choice" ] || exit 0
cmd=${CMD[$choice]}
command -v "${cmd%% *}" >/dev/null \
  || { notify-send -u critical -h string:sound-name:outcome-failure "Settings" "${cmd%% *} is not installed"; exit 1; }
exec bash -c "$cmd"
