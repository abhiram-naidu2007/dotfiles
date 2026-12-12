#!/bin/bash
# record.sh: the screen recorder. loka's REC button and `desk capture rec` (Super+Ctrl+R, the
# capture menu) both drive this one, so a recording started by either is stopped by either.
#   record.sh start FPS DIR SYS MIC [MIC_DEV [OUTPUT|area]]   -> prints the file
#   record.sh pause | stop | status
# without a runtime dir, a private folder in ~/.cache, never /tmp (pid files there decide what is killed)
RUN="${XDG_RUNTIME_DIR:-$HOME/.cache/run}"
STATE_DIR="$RUN/loka"
STATE="$STATE_DIR/record.state"
(umask 077; mkdir -p "$STATE_DIR")

# A recording is a list of segments (SEGS): pause ends the running wf-recorder, resume starts a new
# one with the same arguments (ARGS), stop joins them (ffmpeg). Stopping it with SIGSTOP would keep
# the paused time in the video as a frozen frame.
read_state() {
    PID=""; STARTED=""; PAUSED_AT=""; PAUSED_TOTAL=0; FILE=""; MODULES=""; ARGS=(); SEGS=()
    [ -f "$STATE" ] || return 1
    . "$STATE"
    [ -n "$PAUSED_AT" ] || { [ -n "$PID" ] && kill -0 "$PID" 2>/dev/null; }
}

write_state() {
    # -g: the file is sourced inside read_state, and must set globals there
    declare -p PID STARTED PAUSED_AT PAUSED_TOTAL FILE MODULES ARGS SEGS | sed 's/^declare /declare -g /' > "$STATE.tmp" && mv "$STATE.tmp" "$STATE"
}

# SIGINT lets the recorder finish the file; TERM after 5 s if it hangs.
stop_ffmpeg() {
    [ -n "$1" ] || return 0
    kill -INT "$1" 2>/dev/null
    for _ in $(seq 1 50); do kill -0 "$1" 2>/dev/null || return 0; sleep 0.1; done
    kill -TERM "$1" 2>/dev/null
}

# Start wf-recorder with ARGS into $1; true when it is still running after a moment.
attempt() {
    setsid wf-recorder -y "${ARGS[@]}" -f "$1" >"$STATE_DIR/record.log" 2>&1 < /dev/null &
    PID=$!
    sleep 0.6
    kill -0 "$PID" 2>/dev/null
}

# Join the segments into FILE (stream copy, no re-encode). If joining fails, the segments are kept.
join_segments() {
    local s list="$STATE_DIR/record.list" ok=()
    for s in "${SEGS[@]}"; do [ -s "$s" ] && ok+=("$s"); done
    case "${#ok[@]}" in
        0) return 0 ;;
        1) mv -f "${ok[0]}" "$FILE" ;;
        *) : > "$list"
           for s in "${ok[@]}"; do printf "file '%s'\n" "${s//\'/\'\\\'\'}" >> "$list"; done
           if ffmpeg -y -v error -f concat -safe 0 -i "$list" -c copy -movflags +faststart "$FILE" 2>/dev/null && [ -s "$FILE" ]; then
               rm -f "${ok[@]}"
           else
               rm -f "$FILE"
               notify-send -a Recording -h string:sound-name:outcome-failure -u critical "Recording not joined" "the parts are kept: ${ok[0]%.part0.mp4}.part*.mp4"
           fi
           rm -f "$list" ;;
    esac
    for s in "${SEGS[@]}"; do [ -s "$s" ] || rm -f "$s"; done      # empty parts only
}

default_monitor() {
    local sink
    sink=$(pactl get-default-sink 2>/dev/null)
    [ -n "$sink" ] && printf '%s.monitor\n' "$sink"
}

default_mic() { pactl get-default-source 2>/dev/null; }

unload_modules() {
    local ids="$1"
    for id in $ids; do pactl unload-module "$id" 2>/dev/null; done
}

finalize() {
    f="$1"
    [ -s "$f" ] || return 0
    has_audio=$(ffprobe -v error -select_streams a -show_entries stream=index -of csv=p=0 "$f" 2>/dev/null | head -1)
    tmp="${f%.mp4}.tmp.mp4"
    if [ -n "$has_audio" ]; then
        ffmpeg -y -v error -i "$f" -c copy -movflags +faststart "$tmp" 2>/dev/null
    else
        ffmpeg -y -v error -i "$f" \
               -f lavfi -i anullsrc=channel_layout=stereo:sample_rate=48000 \
               -shortest -c:v copy -c:a aac -b:a 96k \
               -movflags +faststart "$tmp" 2>/dev/null
    fi

    if [ -s "$tmp" ]; then mv -f "$tmp" "$f"; else rm -f "$tmp"; fi
}

case "$1" in
    start)
        if read_state; then echo "already" >&2; exit 1; fi
        FPS="${2:-60}"
        DIR="${3:-$HOME/Videos}"
        SYS="${4:-0}"
        MIC="${5:-0}"
        MIC_DEV="${6:-}"
        OUTPUT="${7:-}"

        DIR="${DIR/#\~/$HOME}"
        mkdir -p "$DIR" || exit 1
        FILE="$DIR/rec-$(date +%F_%H-%M-%S).mp4"

        [ -z "$MIC_DEV" ] && MIC_DEV=$(default_mic)
        SYS_DEV=$(default_monitor)

        MODULES=""
        AUDIO_DEV=""

        if [ "$SYS" = "1" ] && [ "$MIC" = "1" ]; then
            m=$(pactl load-module module-null-sink sink_name=loka_mix \
                    sink_properties=device.description=LokaMix 2>/dev/null) || m=""
            if [ -n "$m" ]; then
                MODULES="$m"
                l1=$(pactl load-module module-loopback source="$SYS_DEV" \
                        sink=loka_mix latency_msec=40 2>/dev/null) && MODULES="$MODULES $l1"
                l2=$(pactl load-module module-loopback source="$MIC_DEV" \
                        sink=loka_mix latency_msec=40 2>/dev/null) && MODULES="$MODULES $l2"
                AUDIO_DEV="loka_mix.monitor"
            else
                AUDIO_DEV="$SYS_DEV"
            fi
        elif [ "$SYS" = "1" ]; then
            AUDIO_DEV="$SYS_DEV"
        elif [ "$MIC" = "1" ]; then
            AUDIO_DEV="$MIC_DEV"
        fi

        gpu=""
        for node in /dev/dri/renderD*; do
            case "$(basename "$(readlink -f "/sys/class/drm/${node##*/}/device/driver")")" in i915|xe|amdgpu|radeon) gpu=$node; break ;; esac
        done

        SEGS=("${FILE%.mp4}.part0.mp4")
        started=0
        if ! command -v wf-recorder >/dev/null; then
            unload_modules "$MODULES"
            notify-send -a Recording -h string:sound-name:outcome-failure -u critical "Recording not started" "wf-recorder is not installed"
            exit 1
        fi
        wl_geo=(-r "$FPS")
        if [ "$OUTPUT" = area ]; then
            # drag a rectangle (Esc or right click cancels); the frame is 2 px in the accent colour
            accent=$(. "$HOME/.cache/theme/colors.sh" 2>/dev/null; printf %s "${accent:-#a2bcfe}")
            read -r x y w h < <(slurp -w 2 -c "${accent}ff" -b '#00000030' -f '%x %y %w %h' 2>/dev/null)
            [ -n "$h" ] || { unload_modules "$MODULES"; exit 1; }
            w=$(( w / 2 * 2 )); h=$(( h / 2 * 2 ))         # H.264 needs even sizes
            if [ "$w" -lt 160 ] || [ "$h" -lt 120 ]; then  # a stray click on the bar or a tiny drag
                unload_modules "$MODULES"
                notify-send -a Recording -t 3500 -i dialog-warning -h string:sound-name:outcome-failure "Recording not started" "area ${w}x${h} is too small: drag a rectangle"
                exit 1
            fi
            wl_geo+=(-g "$x,$y ${w}x${h}")
            sleep 0.15                                     # let the selection frame leave the screen
        elif [ -n "$OUTPUT" ]; then
            wl_geo+=(-o "$OUTPUT")
        fi
        wl_audio=()
        [ -n "$AUDIO_DEV" ] && wl_audio=(--audio="$AUDIO_DEV")
        if [ -n "$gpu" ]; then
            ARGS=("${wl_geo[@]}" "${wl_audio[@]}" -c h264_vaapi -d "$gpu")
            attempt "${SEGS[0]}" && started=1
        fi
        if [ "$started" = 0 ]; then
            rm -f "${SEGS[0]}"
            # no VAAPI encoder: x264 at its fastest preset, about a core at 1080p30
            ARGS=("${wl_geo[@]}" "${wl_audio[@]}" -c libx264 -p preset=ultrafast -p crf=22)
            attempt "${SEGS[0]}" && started=1
        fi

        if [ "$started" = 0 ]; then
            rm -f "${SEGS[0]}"
            unload_modules "$MODULES"
            echo "failed" >&2
            tail -4 "$STATE_DIR/record.log" >&2
            notify-send -a Recording -h string:sound-name:outcome-failure -u critical "Recording did not start" "$(tail -2 "$STATE_DIR/record.log" 2>/dev/null | tr '\n' ' ')"
            exit 1
        fi

        STARTED=$(date +%s)
        PAUSED_AT=""
        PAUSED_TOTAL=0
        write_state
        echo "$FILE"
        ;;

    pause)
        read_state || { echo "idle" >&2; exit 1; }
        if [ -n "$PAUSED_AT" ]; then          # resume: a new segment with the same settings
            seg="${FILE%.mp4}.part${#SEGS[@]}.mp4"
            attempt "$seg" || { tail -2 "$STATE_DIR/record.log" >&2; exit 1; }
            SEGS+=("$seg")
            PAUSED_TOTAL=$(( PAUSED_TOTAL + $(date +%s) - PAUSED_AT ))
            PAUSED_AT=""
        else                                  # pause: finish the running segment
            stop_ffmpeg "$PID"
            PID=""
            PAUSED_AT=$(date +%s)
        fi
        write_state
        ;;

    stop)
        read_state || { echo "idle" >&2; exit 1; }
        stop_ffmpeg "$PID"
        unload_modules "$MODULES"
        rm -f "$STATE"
        join_segments
        finalize "$FILE"
        echo "$FILE"
        ;;

    status)
        if read_state; then
            if [ -n "$PAUSED_AT" ]; then
                echo "paused|${PID:-0}|$STARTED|$(( PAUSED_TOTAL + $(date +%s) - PAUSED_AT ))|$FILE"
            else
                echo "rec|$PID|$STARTED|$PAUSED_TOTAL|$FILE"
            fi
        else
            if [ -f "$STATE" ]; then           # ffmpeg died on its own: keep what it wrote
                . "$STATE"
                unload_modules "$MODULES"
                rm -f "$STATE"
                join_segments
                finalize "$FILE"
            fi
            echo "idle"
        fi
        ;;

    *)
        echo "usage: record.sh start FPS DIR SYS MIC [MIC_DEV [OUTPUT|area]] | pause | stop | status" >&2
        exit 1
        ;;
esac
