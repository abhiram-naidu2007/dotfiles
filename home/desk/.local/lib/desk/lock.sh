#!/bin/bash
# desk lock: lock the screen with swaylock. -f returns once the screen is locked, so swayidle's
# before-sleep waits exactly that long. -F shows failed attempts, -e ignores an empty password.
IMG="$HOME/.cache/theme/lock.png"
SRC="$HOME/dotfiles/src/lockscreen"
# the picture is made once, again only when the generator or its photo changed
if [ ! -s "$IMG" ] || [ "$SRC/generate-lockscreen.sh" -nt "$IMG" ] || [ "$SRC/assets/lock-wallpaper-edit.png" -nt "$IMG" ]; then
    "$SRC/generate-lockscreen.sh"
fi
exec swaylock -f -e -F -c 15192a -i "$IMG" -s fill
