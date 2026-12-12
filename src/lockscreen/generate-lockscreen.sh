#!/bin/bash
# Render the lock screen picture once (not per lock: suspend waits on the locker).
# No clock on the image: swaylock shows a still picture, so a time would be stale.
# Output lives in the user's cache, not a world-writable /tmp path.
WALLPAPER="$HOME/dotfiles/src/lockscreen/assets/lock-wallpaper-edit.png"
OUTPUT="${1:-$HOME/.cache/theme/lock.png}"
INK="#24364a"   # dark blue-grey: readable on the sky area of the picture

# the screen's size (swaylock fills other screens with it); the text was laid out on 1080 rows
SIZE="${2:-$("$HOME/.local/bin/desk" size 2>/dev/null)}"
[[ $SIZE =~ ^[0-9]{3,5}x[0-9]{3,5}$ ]] || SIZE=1920x1080
H=${SIZE#*x}
px() { echo $(( ($1 * H + 540) / 1080 )); }              # a 1080p length on this screen

mkdir -p "$(dirname "$OUTPUT")"
magick "$WALLPAPER" -resize "$SIZE^" -gravity center -extent "$SIZE" \
    -gravity east \
    -font Inter-Display-Bold -pointsize "$(px 88)" -fill "$INK" -annotate "+$(px 150)-$(px 40)" "Locked" \
    -font Inter-Medium -pointsize "$(px 26)" -fill "${INK}cc" -annotate "+$(px 152)+$(px 40)" "Type your password, then Enter" \
    "$OUTPUT.tmp.png" && mv "$OUTPUT.tmp.png" "$OUTPUT"
