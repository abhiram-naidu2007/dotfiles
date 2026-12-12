#!/bin/bash
# Showcase: system monitor, a Pokémon with the machine's details, clock, calendar with a line
# of mathematics, and bars that follow whatever is playing.
# It opens on the workspace you are on when that one is empty, otherwise on the first empty
# one, so it never rearranges windows you already have. Run again to close it (toggle).
# Needs: btop tty-clock fastfetch cava

# niri: the same five panes as three columns on the empty workspace at the bottom of the screen
# (btop 44 %, fetch 26 %, then clock / calendar / cava stacked in the last 30 %)
PANE="$HOME/.local/lib/desk/showcase-pane.sh"
T="ghostty --gtk-single-instance=false --window-padding-x=18 --window-padding-y=14 --confirm-close-surface=false"
ids=$(niri msg -j windows | jq -r '.[] | select(.app_id // "" | startswith("dev.showcase.")) | .id')
if [ "${1:-}" = stop ] || [ -n "$ids" ]; then
    for id in $ids; do niri msg action close-window --id "$id"; done
    exit 0
fi
for c in btop tty-clock fastfetch cava jq; do
    command -v "$c" >/dev/null || { notify-send -h string:sound-name:outcome-failure "showcase" "missing: $c"; exit 1; }
done
last=$(niri msg -j workspaces | jq -r '. as $a | ($a[] | select(.is_focused) | .output) as $o
    | [$a[] | select(.output == $o)] | max_by(.idx) | .idx')
niri msg action focus-workspace "$last"
# start one pane and wait until its window is there (and focused): prints its id
pane() {
    local cls=$1; shift
    $T --class="dev.showcase.$cls" "$@" >/dev/null 2>&1 &
    for _ in $(seq 100); do
        id=$(niri msg -j windows | jq -r --arg a "dev.showcase.$cls" '.[] | select(.app_id == $a) | .id')
        [ -n "$id" ] && { echo "$id"; return; }
        sleep 0.05
    done
    return 1
}
pane btop --font-size=10 -e btop >/dev/null && niri msg action set-column-width 44%
pane fetch --font-size=10 -e "$PANE" fetch >/dev/null && niri msg action set-column-width 26%
pane clock --font-size=13 -e tty-clock -c -C 4 -f "%A, %d %B" >/dev/null && niri msg action set-column-width 30%
clock=$(niri msg -j focused-window | jq -r .id)
pane cal --font-size=14 -e "$PANE" cal >/dev/null && niri msg action consume-or-expel-window-left
cal=$(niri msg -j focused-window | jq -r .id)
pane cava --font-size=10 -e cava >/dev/null && niri msg action consume-or-expel-window-left
niri msg action set-window-height --id "$clock" 26%
niri msg action set-window-height --id "$cal" 40%
niri msg action focus-column-first
exit 0
