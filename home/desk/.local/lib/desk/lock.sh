#!/bin/bash
# desk lock: lock with hyprlock, falling back to plain swaylock if hyprlock fails to start.
STATE="${XDG_RUNTIME_DIR:-$HOME/.cache}/desk-lock.state"
pgrep -xu "$EUID" 'swaylock|hyprlock' >/dev/null && exit 0
if command -v hyprlock >/dev/null; then
    rm -f "$STATE"
    # shellcheck disable=SC2016
    setsid -f bash -c 'hyprlock -v --no-fade-in 2>&1 | {
        if grep -qm1 "onLockLocked called"; then echo locked; else echo failed; fi > "$1.new"
        mv "$1.new" "$1"
        cat > /dev/null
    }' _ "$STATE" > /dev/null 2>&1 < /dev/null
    for ((i = 0; i < 150; i++)); do [ -s "$STATE" ] && break; sleep 0.02; done
    [ "$(cat "$STATE" 2>/dev/null)" = failed ] || exit 0
fi
[ -r "$HOME/.cache/theme/colors.sh" ] && . "$HOME/.cache/theme/colors.sh"
args=(-f -e -F -c "${bg_hex:-121212}")
IMG="$HOME/dotfiles/src/lockscreen/assets/lock-wallpaper-edit.png"
[ -s "$IMG" ] && args+=(-i "$IMG" -s fill)
swaylock "${args[@]}" && exit 0
rc=$?
notify-send -a lock -u critical -h string:sound-name:outcome-failure "Screen NOT locked" "swaylock exited with $rc"
exit "$rc"
