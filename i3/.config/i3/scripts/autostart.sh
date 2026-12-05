#!/bin/bash
systemctl --user import-environment DISPLAY XAUTHORITY PATH XDG_SESSION_TYPE XDG_CURRENT_DESKTOP
dbus-update-activation-environment --systemd DISPLAY XAUTHORITY 2>/dev/null
pkill -x polybar; pkill -x dunst; pkill -x nm-applet; pkill -x blueman-applet; pkill -f '/usr/bin/autotiling'
pgrep -x picom >/dev/null && ! systemctl --user -q is-active picom.service && pkill -x picom
pgrep -x loka >/dev/null && ! systemctl --user -q is-active loka.service && pkill -x loka
systemctl --user restart picom.service loka.service

pgrep -x xsettingsd >/dev/null || setsid xsettingsd >/dev/null 2>&1 &

xset s 600 600
xset dpms 0 0 900
xset r rate 220 50
xsetroot -cursor_name left_ptr
tp=$(xinput list --name-only | grep -i touchpad | head -1)
if [ -n "$tp" ]; then
    xinput set-prop "$tp" "libinput Tapping Enabled" 1
    xinput set-prop "$tp" "libinput Natural Scrolling Enabled" 0
fi
if pgrep -f "xfce-settings.sh --watch" >/dev/null; then
    ~/.config/i3/scripts/xfce-settings.sh >/dev/null 2>&1 &
else
    setsid ~/.config/i3/scripts/xfce-settings.sh --watch >/dev/null 2>&1 &
fi
