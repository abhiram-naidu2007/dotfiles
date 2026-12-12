#!/bin/bash
# desk lock: lock the screen with swaylock. -f returns once the screen is locked, so swayidle's
# before-sleep waits exactly that long. -F shows failed attempts, -e ignores an empty password.
# Locking never waits for the picture: a missing one locks on plain colour, a stale one is
# redrawn in the background for the next lock.
IMG="$HOME/.cache/theme/lock.png"
SRC="$HOME/dotfiles/src/lockscreen"
# already locked (a second swaylock would fail and look like an error)
pgrep -xu "$EUID" swaylock >/dev/null && exit 0
if [ ! -s "$IMG" ] || [ "$SRC/generate-lockscreen.sh" -nt "$IMG" ] || [ "$SRC/assets/lock-wallpaper-edit.png" -nt "$IMG" ]; then
    setsid -f nice -n 19 "$SRC/generate-lockscreen.sh" >/dev/null 2>&1 < /dev/null
fi
args=(-f -e -F -c 15192a)
[ -s "$IMG" ] && args+=(-i "$IMG" -s fill)
swaylock "${args[@]}" && exit 0
rc=$?
notify-send -a lock -u critical -h string:sound-name:outcome-failure "Screen NOT locked" "swaylock exited with $rc"
exit "$rc"
