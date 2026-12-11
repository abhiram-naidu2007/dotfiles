#!/bin/bash
# without a runtime dir, a private folder in ~/.cache, never /tmp (pid files there decide what is killed)
RUN="${XDG_RUNTIME_DIR:-$HOME/.cache/run}"
STATE_DIR="$RUN/loka"
STATE="$STATE_DIR/record.state"
(umask 077; mkdir -p "$STATE_DIR")

# A recording is a list of segments (SEGS): pause ends the running ffmpeg, resume starts a new one
# with the same arguments (ARGS), stop joins them. Stopping ffmpeg with SIGSTOP instead would keep
# the paused time in the video as a frozen frame: x11grab stamps frames with the wall clock.
read_state() {
    PID=""; STARTED=""; PAUSED_AT=""; PAUSED_TOTAL=0; FILE=""; MODULES=""; ARGS=(); SEGS=(); LEGACY=""
    if [ ! -f "$STATE" ]; then
        local rp="$RUN/rice-rec.pid" rf="$RUN/rice-rec.path"
        [ -s "$rp" ] || return 1
        PID=$(<"$rp")
        kill -0 "$PID" 2>/dev/null || return 1
        FILE=$(cat "$rf" 2>/dev/null)
        STARTED=$(( $(date +%s) - $(ps -o etimes= -p "$PID" | tr -d ' ') ))
        LEGACY=1
        return 0
    fi
    . "$STATE"
    [ -n "$PAUSED_AT" ] || { [ -n "$PID" ] && kill -0 "$PID" 2>/dev/null; }
}

write_state() {
    # -g: the file is sourced inside read_state, and must set globals there
    declare -p PID STARTED PAUSED_AT PAUSED_TOTAL FILE MODULES REC_BIN ARGS SEGS | sed 's/^declare /declare -g /' > "$STATE.tmp" && mv "$STATE.tmp" "$STATE"
}

# SIGINT lets ffmpeg finish the file; TERM after 5 s if it hangs.
stop_ffmpeg() {
    [ -n "$1" ] || return 0
    kill -INT "$1" 2>/dev/null
    for _ in $(seq 1 50); do kill -0 "$1" 2>/dev/null || return 0; sleep 0.1; done
    kill -TERM "$1" 2>/dev/null
}

# Start ffmpeg or wf-recorder with ARGS into $1; true when it is still running after a moment.
attempt() {
    if [ "${REC_BIN:-ffmpeg}" = "wf-recorder" ]; then
        setsid wf-recorder "${ARGS[@]}" -f "$1" >"$STATE_DIR/record.log" 2>&1 < /dev/null &
    else
        setsid ffmpeg -loglevel error "${ARGS[@]}" "$1" >"$STATE_DIR/record.log" 2>&1 < /dev/null &
    fi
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
        if [ -n "${WAYLAND_DISPLAY:-}" ]; then
            if ! command -v wf-recorder >/dev/null; then
                unload_modules "$MODULES"
                notify-send -a Recording -h string:sound-name:outcome-failure -u critical "Recording not started" "wf-recorder is not installed"
                exit 1
            fi
            REC_BIN="wf-recorder"
            wl_geo=()
            if [ "$OUTPUT" = area ]; then
                sel=$(slurp 2>/dev/null) || { unload_modules "$MODULES"; exit 1; }
                wl_geo=(-g "$sel")
                sleep 0.15
            elif [ -n "$OUTPUT" ]; then
                wl_geo=(-o "$OUTPUT")
            fi
            wl_audio=()
            [ -n "$AUDIO_DEV" ] && wl_audio=(--audio="$AUDIO_DEV")
            if [ -n "$gpu" ]; then
                ARGS=("${wl_geo[@]}" "${wl_audio[@]}" -c h264_vaapi -d "$gpu")
                attempt "${SEGS[0]}" && started=1
            fi
            if [ "$started" = 0 ]; then
                rm -f "${SEGS[0]}"
                ARGS=("${wl_geo[@]}" "${wl_audio[@]}" -c libx264)
                attempt "${SEGS[0]}" && started=1
            fi
        else
            REC_BIN="ffmpeg"
            X=0; Y=0
            read -r W H < <(xdotool getdisplaygeometry)
            if [ "$OUTPUT" = area ]; then
                sel=$(slop -o -b 2 -c 1,1,1,1 -f '%x %y %w %h' 2>/dev/null) || { unload_modules "$MODULES"; exit 1; }
                read -r X Y W H <<< "$sel"
                sleep 0.15
            elif [ -n "$OUTPUT" ]; then
                geo=$(xrandr --listmonitors 2>/dev/null | awk -v o="$OUTPUT" '$NF == o { print $3 }')
                if [ -n "$geo" ]; then
                    W=${geo%%/*}; rest=${geo#*x}; H=${rest%%/*}
                    X=$(sed -E 's/.*\+([0-9]+)\+([0-9]+)$/\1/' <<< "$geo"); Y=$(sed -E 's/.*\+([0-9]+)\+([0-9]+)$/\2/' <<< "$geo")
                fi
            fi
            W=$(( W / 2 * 2 )); H=$(( H / 2 * 2 ))
            if [ "$W" -lt 160 ] || [ "$H" -lt 120 ]; then
                unload_modules "$MODULES"
                notify-send -a Recording -h string:sound-name:outcome-failure -i dialog-warning "Recording not started" "area ${W}x${H} is too small"
                exit 1
            fi
            grab=(-f x11grab -framerate "$FPS" -video_size "${W}x${H}" -i "${DISPLAY:-:0}+${X},${Y}")
            audio=()
            [ -n "$AUDIO_DEV" ] && audio=(-f pulse -i "$AUDIO_DEV" -c:a aac -b:a 160k)

            if [ -n "$gpu" ]; then
                ARGS=(-vaapi_device "$gpu" "${grab[@]}" "${audio[@]}" \
                    -vf 'format=bgr0,hwupload,scale_vaapi=format=nv12' -c:v h264_vaapi -qp 22)
                attempt "${SEGS[0]}" && started=1
            fi
            if [ "$started" = 0 ]; then
                rm -f "${SEGS[0]}"
                ARGS=("${grab[@]}" "${audio[@]}" -c:v libx264 -preset ultrafast -crf 22 -pix_fmt yuv420p)
                attempt "${SEGS[0]}" && started=1
            fi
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
        [ -z "$LEGACY" ] || { echo "this recording was started by capture.sh and cannot pause" >&2; exit 1; }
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
        if [ -n "$LEGACY" ]; then
            rm -f "$RUN/rice-rec.pid" "$RUN/rice-rec.path"
        else
            join_segments
        fi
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
