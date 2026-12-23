#!/bin/sh
# Show / hide limusic. Started on first use, never at login.
# rice.so restyles it in the desktop palette (dotfiles/src/limusic).
launch() {
    # WebKit on NVIDIA's EGL segfaults (SkiaGPUWorker in libnvidia-eglcore) and wakes the dGPU;
    # the Intel GPU drives the screen, so render there.
    mesa=/usr/share/glvnd/egl_vendor.d/50_mesa.json
    [ -r "$mesa" ] && export __EGL_VENDOR_LIBRARY_FILENAMES="$mesa"
    rice="$HOME/.local/lib/limusic-rice/rice.so"
    [ -r "$rice" ] && export LD_PRELOAD="$rice${LD_PRELOAD:+:$LD_PRELOAD}"
    setsid "$HOME/.local/bin/scoped" "$HOME/.local/bin/limusic.AppImage" >/dev/null 2>&1 < /dev/null &
}
pgrep -x limusic-app >/dev/null || { launch; exit 0; }   # the niri config floats it
exec "$HOME/.local/bin/desk" toggle '.*limusic.*' true
