#!/bin/bash
# Only the i3 that is the login session takes the user's services: an i3 started for a test
# inside a desktop (Xephyr, Xvfb) shares that desktop's session id but not its display, and
# must not move the live bar, picom and hop over to itself.
if [ -n "${XDG_SESSION_ID:-}" ] && d=$(loginctl show-session "$XDG_SESSION_ID" -p Display --value 2>/dev/null) && [ -n "$d" ] && [ "$d" != "$DISPLAY" ]; then
  exit 0
fi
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
    # macOS's default trackpad pointer curve, as libinput's custom profile: slow and precise
    # for small movements (4.5 px per mm of finger), quick for fast ones (25 px/mm at 300 mm/s),
    # where libinput's own curve is flat 10.5 px/mm. Points from omarchy-dots' measurement of
    # the macOS curve (github.com/Blueemi/omarchy-dots, config/hypr/input.lua), output scaled
    # to this screen (5.58 px/mm against the MacBook's 5.0 pt/mm). Input is in device units
    # per ms and this pad has 31.4 units per mm (HID descriptor: 3831 over 122 mm), so one
    # step is 11 mm/s. Only for this pad: another one has other units.
    # Scrolling and the rest stay exactly as fast as before: 0.335 out per unit in, which is
    # libinput's touchpad constant (0.9 x 0.2968 x 1000 dpi / 797.6 dpi).
    if [ "$tp" = "ELAN0788:00 04F3:321A Touchpad" ]; then
        xinput set-prop "$tp" "libinput Accel Custom Motion Step" 0.3454
        xinput set-prop "$tp" "libinput Accel Custom Motion Points" 0 0.0494 0.1122 0.2128 0.3202 \
            0.4411 0.5784 0.7324 0.9033 1.091 1.296 1.518 1.757 2.013 2.286 2.577 2.884 3.208 3.549 \
            3.906 4.28 4.67 5.076 5.496 5.93 6.378 6.837 7.309 7.792 8.284 8.786 9.297 9.815 10.34 \
            10.87 11.41 11.95 12.5 13.05 13.6 14.15 14.71 15.26 15.82 16.37 16.92 17.47 18.01 18.55 \
            19.08 19.61 20.13 20.65 21.15 21.65 22.13 22.61 23.07 23.52 23.96 24.38 24.79 25.19 25.57
        xinput set-prop "$tp" "libinput Accel Custom Scroll Step" 1
        xinput set-prop "$tp" "libinput Accel Custom Scroll Points" 0 0.335
        xinput set-prop "$tp" "libinput Accel Custom Fallback Step" 1
        xinput set-prop "$tp" "libinput Accel Custom Fallback Points" 0 0.335
        # adaptive, flat, custom (XFCE's Mouse and Touchpad dialog keeps its own copy)
        xinput set-prop "$tp" "libinput Accel Profile Enabled" 0 0 1
    fi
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
