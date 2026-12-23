#!/bin/bash
# launcher.sh [apps|files|docs|web|calc|windows|keys [WORD]]: open the launcher on that tab.
#   keys = every key and command of this desktop; WORD pre-filters it (keys zathura).
#   docs = the Files tab already filtered to PDFs, newest first: the reading list.
# Ctrl+Tab / Shift+Left/Right change tab and keep what you typed.
LIB="$HOME/.local/lib/rofi"
show=combi filter='' match=fuzzy   # fuzzy: ffx finds Firefox, sysmon System Monitor
case "${1:-apps}" in
  files)   show=files ;;
  docs)    show=files; filter="pdf: " ;;
  web)     show=web ;;
  calc)    show=calc ;;
  windows) show=window ;;
  keys)    show=help; match=normal; [ -n "$2" ] && filter="$2 " ;;
esac
WEB="web:$HOME/.config/rofi/scripts/web.sh"
KEYS="help:$HOME/.config/rofi/scripts/keys.sh"
SEARCH=search
[ -r "$LIB/search.so" ] || SEARCH="search:$HOME/.config/rofi/scripts/search.sh"
modes="combi,files,$WEB,calc,$KEYS"
if ! [ -r "$LIB/files.so" ] || ! command -v evry >/dev/null; then   # not built yet: plain launcher
  modes="combi,$WEB,$KEYS"
  case $show in files|calc) show=combi; filter= ;; esac
fi
# keep the file index fresh; the launcher never waits for it
(evry index --if-older 20 >/dev/null 2>&1 &)

SOCK="${XDG_RUNTIME_DIR:-/tmp}/loka-${WAYLAND_DISPLAY:-wayland-1}.sock"
DROP=
[ -S "$SOCK" ] && DROP="window { location: north; anchor: north; y-offset: 46px; }"
ROFI_PLUGIN_PATH="$LIB" XDG_CURRENT_DESKTOP=niri rofi -drun-exclude-categories X-XFCE -sort -sorting-method fzf -matching $match \
  -modes "$modes" -show "$show" -combi-modes "drun,$SEARCH" -combi-hide-mode-prefix -display-combi "󰀻  Apps" -theme launcher ${filter:+-filter "$filter"} \
  -kb-custom-1 "Control+y" -kb-custom-2 "Control+t" -kb-custom-3 "Control+o" -kb-custom-4 "Control+i" \
  -theme-str "$DROP" &
pid=$!
busctl --user call org.freedesktop.systemd1 /org/freedesktop/systemd1 org.freedesktop.systemd1.Manager StartTransientUnit 'ssa(sv)a(sa(sv))' "app-rofi-$pid.scope" fail 3 PIDs au 1 "$pid" Slice s app.slice CollectMode s inactive-or-failed 0 >/dev/null 2>&1 &
wait "$pid"
rc=$?
[ "$rc" -eq 0 ] || [ "$rc" -ge 11 ] && [ -S "$SOCK" ] && "$HOME/.local/bin/loka" msg launched >/dev/null 2>&1
exit "$rc"
