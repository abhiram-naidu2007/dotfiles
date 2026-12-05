#!/bin/bash
# Runs on every i3 start and restart (exec_always; a plain reload does not run it). Must be idempotent.
# No xfsettingsd here: it grabs XFCE shortcuts (Super_L etc.) and breaks i3 keys.
# Restart picom/polybar so config edits apply. Wait for the old one to exit
# first: a second picom refuses to start while the first holds the compositor.
restart() {   # SIGKILL after 2 s if it hangs
    pkill -x "$1"; for _ in $(seq 40); do pgrep -x "$1" >/dev/null || return; sleep 0.05; done; pkill -9 -x "$1"
}
~/.config/i3/scripts/compositor.sh        # picom, with the shadow and shader of the current mood
if [ -e "$HOME/.config/loka/shell-on" ]; then
    pkill -x polybar; pkill -x dunst
    restart loka
    setsid sh -c 'mv -f "$0" "$0.1" 2>/dev/null; RUST_BACKTRACE=1 "$HOME/.local/bin/loka" >"$0" 2>&1; echo "loka exited $? at $(date "+%F %T")" >>"$0"' "$HOME/.local/state/loka/loka.log" >/dev/null 2>&1 &
else
    restart loka
    restart polybar; setsid polybar -q main >/dev/null 2>&1 &
    pgrep -x dunst >/dev/null || setsid dunst >/dev/null 2>&1 &
    pgrep -x xfce4-clipman >/dev/null || setsid xfce4-clipman >/dev/null 2>&1 &
fi
# system python only: a user-site python-xlib in ~/.local breaks i3ipc
pgrep -f "^/usr/bin/python3 -s /usr/bin/autotiling" >/dev/null || setsid /usr/bin/python3 -s /usr/bin/autotiling >/dev/null 2>&1 &
pgrep -x blueman-applet >/dev/null || setsid blueman-applet >/dev/null 2>&1 &
# xsettingsd only announces the GTK theme, so open apps follow `rice mode` (it grabs no keys)
pgrep -x xsettingsd >/dev/null || setsid xsettingsd >/dev/null 2>&1 &

# Settings XFCE used to apply (xfsettingsd is off in i3)
xset s 600 600            # screensaver (xss-lock locks) after 10 min idle
xset dpms 0 0 900         # screen off after 15 min
xset r rate 220 50        # key repeat: 220 ms delay, 50/s
xsetroot -cursor_name left_ptr  # arrow, not the X cross, over the desktop
# Touchpad defaults first; the XFCE settings below are applied after them and win
tp=$(xinput list --name-only | grep -i touchpad | head -1)
if [ -n "$tp" ]; then
    xinput set-prop "$tp" "libinput Tapping Enabled" 1
    xinput set-prop "$tp" "libinput Natural Scrolling Enabled" 0
fi
# XFCE mouse/touchpad/keyboard settings, live: change them in the XFCE dialogs and they apply here
# (on an i3 restart the watcher is already running: apply once, so the defaults above do not stick)
if pgrep -f "xfce-settings.sh --watch" >/dev/null; then
    ~/.config/i3/scripts/xfce-settings.sh >/dev/null 2>&1 &
else
    setsid ~/.config/i3/scripts/xfce-settings.sh --watch >/dev/null 2>&1 &
fi
