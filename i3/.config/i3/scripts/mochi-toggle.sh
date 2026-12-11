#!/bin/bash
# Summon the desktop cat, or send it away if it is already out.
pkill -x mochi && exit 0
[ -x "$HOME/.local/bin/mochi" ] || { notify-send -h string:sound-name:outcome-failure "mochi" "$HOME/.local/bin/mochi not found"; exit 1; }
exec setsid "$HOME/.local/bin/mochi"
