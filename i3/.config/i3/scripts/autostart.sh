#!/bin/bash
systemctl --user import-environment DISPLAY XAUTHORITY PATH XDG_SESSION_TYPE XDG_CURRENT_DESKTOP
# a niri session that ended without cleaning up must not leave Wayland set: picom.service
# refuses to start while WAYLAND_DISPLAY is in the environment
systemctl --user unset-environment WAYLAND_DISPLAY NIRI_SOCKET
dbus-update-activation-environment --systemd DISPLAY XAUTHORITY 2>/dev/null
pgrep -x picom >/dev/null && ! systemctl --user -q is-active picom.service && pkill -x picom
pgrep -x loka >/dev/null && ! systemctl --user -q is-active loka.service && pkill -x loka
systemctl --user restart picom.service loka.service
# gestures, hot corners, autotiling, Mission Control pictures (only once hop is installed)
[ -x "$HOME/.local/bin/hop" ] && systemctl --user restart hop.service

pgrep -x xsettingsd >/dev/null || setsid xsettingsd >/dev/null 2>&1 &

xset s 600 600
xset dpms 0 0 900
xset r rate 220 50
xsetroot -cursor_name left_ptr
tp=$(xinput list --name-only | grep -i touchpad | head -1)
if [ -n "$tp" ]; then
    xinput set-prop "$tp" "libinput Tapping Enabled" 1
    # press with two fingers = right click, three = middle, anywhere on the pad: as on a Mac
    # and as in niri (click-method "clickfinger"), not the bottom corner zones
    xinput set-prop "$tp" "libinput Click Method Enabled" 0 1 2>/dev/null
fi
# natural scrolling, as on a Mac: the content follows the fingers (and the wheel), on every
# pointer that has the setting. XFCE's Mouse and Touchpad dialog can still change it per device.
xinput list --id-only 2>/dev/null | while read -r id; do
    xinput list-props "$id" 2>/dev/null | grep -q "libinput Natural Scrolling Enabled (" &&
        xinput set-prop "$id" "libinput Natural Scrolling Enabled" 1 2>/dev/null
done
if pgrep -f "xfce-settings.sh --watch" >/dev/null; then
    ~/.config/i3/scripts/xfce-settings.sh >/dev/null 2>&1 &
else
    setsid ~/.config/i3/scripts/xfce-settings.sh --watch >/dev/null 2>&1 &
fi
