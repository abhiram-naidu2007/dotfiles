#!/bin/bash
# Pick a Thorium profile in rofi and open a new window in it.
# No profiles yet (Thorium never run): just open Thorium.
profiles=$(python3 -I -c "
import json, os
try:
    s = json.load(open(os.path.expanduser('~/.config/thorium/Local State')))
except (OSError, ValueError):
    raise SystemExit
for k, v in s.get('profile', {}).get('info_cache', {}).items():
    print(v.get('name', k) + ' [' + k + ']')")
[ -z "$profiles" ] && exec "$HOME/.local/bin/scoped" thorium-browser --new-window
choice=$(rofi -dmenu -i -p "󰖟" -mesg "Thorium profile" -theme-str 'window {width: 24em;} listview {lines: 4;}' <<<"$profiles")
[ -z "$choice" ] && exit 0
dir=${choice##*[}; dir=${dir%]}
exec "$HOME/.local/bin/scoped" thorium-browser --profile-directory="$dir" --new-window
