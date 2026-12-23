#!/bin/bash
PANE="$HOME/.local/lib/desk/showcase-pane.sh"
T=(ghostty --gtk-single-instance=false --window-padding-x=18 --window-padding-y=14 --confirm-close-surface=false)

ids=$(niri msg -j windows | jq -r '.[] | select(.app_id // "" | startswith("dev.showcase.")) | .id')
if [ "${1:-}" = stop ] || [ -n "$ids" ]; then
    for id in $ids; do niri msg action close-window --id "$id"; done
    exit 0
fi
for c in ghostty btop fastfetch cal jq; do
    command -v "$c" >/dev/null || { notify-send -a desk -h string:sound-name:outcome-failure "showcase" "missing: $c"; exit 1; }
done

last=$(niri msg -j workspaces | jq -r '. as $a | ($a[] | select(.is_focused) | .output) as $o
    | [$a[] | select(.output == $o)] | max_by(.idx) | .idx')
niri msg action focus-workspace "$last"

pane() {
    local cls=$1 id; shift
    "${T[@]}" --class="dev.showcase.$cls" "$@" >/dev/null 2>&1 &
    for _ in $(seq 100); do
        id=$(niri msg -j windows | jq -r --arg a "dev.showcase.$cls" '.[] | select(.app_id == $a) | .id')
        if [ -n "$id" ]; then
            sleep 0.3
            niri msg action focus-window --id "$id"
            echo "$id"
            return
        fi
        sleep 0.05
    done
    return 1
}

pane btop --font-size=10 -e btop >/dev/null && niri msg action set-column-width 44%
pane fetch --font-size=10 -e "$PANE" fetch >/dev/null && niri msg action set-column-width 26%
clock=$(pane clock --font-size=13 -e "$PANE" clock) && niri msg action set-column-width 30%
cal=$(pane cal --font-size=14 -e "$PANE" cal) && niri msg action consume-or-expel-window-left
if command -v cava >/dev/null; then
    pane cava --font-size=10 -e cava >/dev/null && niri msg action consume-or-expel-window-left
    [ -n "$clock" ] && niri msg action set-window-height --id "$clock" 26%
    [ -n "$cal" ] && niri msg action set-window-height --id "$cal" 40%
fi
niri msg action focus-column-first
