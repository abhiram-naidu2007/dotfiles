#!/bin/bash
if [ "$1" = run ]; then
    . "$HOME/.cache/theme/colors.sh" 2>/dev/null
    exec picom --shadow-opacity "${shadow_opacity:-0.42}" ${picom_shader:+--window-shader-fg "$picom_shader"}
fi
exec systemctl --user restart picom.service
