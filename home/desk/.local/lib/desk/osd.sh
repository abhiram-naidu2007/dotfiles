#!/bin/bash
# osd.sh vol up|down|mute | mic mute | bri up|down  -> change + OSD on the loka island
# Volume: pactl and wpctl (PipeWire). Brightness: logind D-Bus (no root / video group needed).
STEP=5
SOCK="${XDG_RUNTIME_DIR:-/tmp}/loka-${WAYLAND_DISPLAY:-wayland-1}.sock"
# Held keys speed up: 5 % steps, then 10 % after 4 repeats and 20 % after 10, when the
# presses come less than 280 ms apart. Values snap to the step, so they stay round.
accel() {
    local f="${XDG_RUNTIME_DIR:-$HOME/.cache/run}/osd-repeat-$1" now last n
    [ -d "${f%/*}" ] || (umask 077; mkdir -p "${f%/*}")
    now=${EPOCHREALTIME/.}; now=${now:0:13}
    { read -r last n < "$f"; } 2>/dev/null || { last=0; n=0; }
    if [ $((now - last)) -lt 280 ]; then n=$((n + 1)); else n=0; fi
    echo "$now $n" > "$f"
    if [ "$n" -ge 10 ]; then STEP=20; elif [ "$n" -ge 4 ]; then STEP=10; fi
}
notify() { # tag icon title value text
    if [ -S "$SOCK" ]; then
        [ "$1" = bri ] && "$HOME/.local/bin/loka" msg brightness "$4" >/dev/null 2>&1
        return 0
    fi
    # without loka (it could not start): a notification with a bar, replacing the last one
    local idf="${XDG_RUNTIME_DIR:-$HOME/.cache/run}/osd-id" id
    id=$(cat "$idf" 2>/dev/null)
    notify-send -a osd -t 1500 -i "$2" -h "int:value:$4" ${id:+-r "$id"} -p "$3" "$5" > "$idf.new" 2>/dev/null \
        && mv "$idf.new" "$idf"
}
top() {
    if grep -qE '"loud": *false' "${XDG_CONFIG_HOME:-$HOME/.config}/loka/shell.json" 2>/dev/null; then echo 100; else echo 150; fi
}
vol() {
    local max held raw peak each
    case "$1" in
        up|down)
            accel vol
            max=$(top)
            { read -r _ held < "${XDG_RUNTIME_DIR:-$HOME/.cache/run}/osd-repeat-vol"; } 2>/dev/null || held=0
            raw=$(LC_ALL=C pactl get-sink-volume @DEFAULT_SINK@ 2>/dev/null | grep -oE '[0-9]+ +/' | tr -d ' /')
            [ -n "$raw" ] || exit 1
            peak=$(sort -n <<<"$raw" | tail -1); cur=$(( (peak * 100 + 32768) / 65536 ))
            [ "$1" = up ] && [ "$cur" -ge 100 ] && STEP=5
            if [ "$1" = up ]; then t=$(( (cur / STEP + 1) * STEP )); else t=$(( (cur + STEP - 1) / STEP * STEP - STEP )); fi
            [ "$1" = up ] && [ "$held" -gt 0 ] && [ "$cur" -le 100 ] && [ "$t" -gt 100 ] && t=100
            [ "$t" -gt "$max" ] && t=$max; [ "$t" -lt 0 ] && t=0
            [ "$1" = up ] && wpctl set-mute @DEFAULT_AUDIO_SINK@ 0
            mapfile -t each < <(awk -v p="$peak" -v t="$t" '{printf "%.0f\n", (p > 0 ? $1 / p : 1) * t * 655.36}' <<<"$raw")
            pactl set-sink-volume @DEFAULT_SINK@ "${each[@]}"
            notify vol audio-volume-high "Volume" "$t" "${t}%" ;;
        mute)
            wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle
            [ -S "$SOCK" ] && return 0
            out=$(wpctl get-volume @DEFAULT_AUDIO_SINK@)
            pct=$(awk '{printf "%.0f", $2*100}' <<<"$out")
            case "$out" in
                *MUTED*) notify vol audio-volume-muted "Volume" 0 "muted" ;;
                *)       notify vol audio-volume-high "Volume" "$pct" "${pct}%" ;;
            esac ;;
    esac
}
mic() {
    wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle
    [ -S "$SOCK" ] && return 0
    case "$(wpctl get-volume @DEFAULT_AUDIO_SOURCE@)" in
        *MUTED*) notify mic microphone-sensitivity-muted "Microphone" 0 "muted" ;;
        *)       notify mic microphone-sensitivity-high "Microphone" 100 "on" ;;
    esac
}
bri() {
    accel bri
    local ds=(/sys/class/backlight/*)
    local d=${ds[0]}
    [ -e "$d/brightness" ] || exit 0                       # no backlight (an external screen)
    cur=$(<"$d/brightness"); max=$(<"$d/max_brightness")
    step=$((max * STEP / 100)); min=$((max / 100)); [ "$min" -lt 1 ] && min=1
    if [ "$1" = up ]; then new=$((cur + step)); else new=$((cur - step)); fi
    [ "$new" -gt "$max" ] && new=$max
    [ "$new" -lt "$min" ] && new=$min
    busctl call org.freedesktop.login1 /org/freedesktop/login1/session/auto \
        org.freedesktop.login1.Session SetBrightness ssu backlight "${d##*/}" "$new" >/dev/null
    notify bri display-brightness "Brightness" $((new * 100 / max)) "$((new * 100 / max))%"
}
case "${1:-}" in vol) [ $# -ge 2 ] || exit 1; vol "$2" ;; mic) mic ;; bri) [ $# -ge 2 ] || exit 1; bri "$2" ;; *) echo "usage: osd.sh vol up|down|mute | mic | bri up|down"; exit 1 ;; esac
