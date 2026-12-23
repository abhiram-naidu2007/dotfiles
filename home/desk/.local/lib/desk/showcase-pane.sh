#!/bin/bash
export PATH="$HOME/.local/bin:$PATH"
nap=
printf '\033[?25l'
trap '[ -n "$nap" ] && kill "$nap" 2>/dev/null; printf "\033[?25h"' EXIT
trap 'exit 0' HUP TERM INT
trap : WINCH

rest() {
    sleep "$1" & nap=$!
    wait "$nap"
    kill "$nap" 2>/dev/null
    nap=
}

centre() {
    local width=$1 height=$2 pad top
    pad=$(( ($(tput cols) - width) / 2 )); (( pad < 0 )) && pad=0
    top=$(( ($(tput lines) - height) / 2 )); (( top < 0 )) && top=0
    clear
    while (( top-- > 0 )); do echo; done
    sed "s/^/$(printf '%*s' "$pad" '')/"
}

DIGITS=(
    "███ █ █ █ █ █ █ ███" " █  ██   █   █  ███" "███   █ ███ █   ███" "███   █ ███   █ ███" "█ █ █ █ ███   █   █"
    "███ █   ███   █ ███" "███ █   ███ █ █ ███" "███   █   █   █   █" "███ █ █ ███ █ █ ███" "███ █ █ ███   █ ███"
)

clock() {
    local now row i c cell line
    now=$(date +%H:%M)
    for row in 0 1 2 3 4; do
        line=
        for (( i = 0; i < ${#now}; i++ )); do
            c=${now:i:1}
            if [ "$c" = : ]; then
                cell=" "; [[ $row == [13] ]] && cell="█"
                line+="${cell}${cell}  "
            else
                cell=${DIGITS[c]:row*4:3}
                line+="${cell:0:1}${cell:0:1}${cell:1:1}${cell:1:1}${cell:2:1}${cell:2:1}  "
            fi
        done
        printf '\033[34m%s\033[0m\n' "${line%"${line##*[! ]}"}"
    done
    echo
    date '+%A, %d %B'
}

case "${1:-}" in
    fetch)
        next=0
        while :; do
            if (( SECONDS >= next )); then sprite=$(rice-greet --path); next=$(( SECONDS + 900 )); fi
            pad=$(( ($(tput cols) - 34) / 2 )); (( pad < 0 )) && pad=0
            clear
            fastfetch --logo-position top --logo-padding-left "$pad" ${sprite:+--file-raw "$sprite"}
            rest $(( next > SECONDS ? next - SECONDS : 1 ))
        done ;;
    clock)
        while :; do
            clock | centre 34 7
            rest $(( 60 - 10#$(date +%S) ))
        done ;;
    cal)
        while :; do
            cal | sed -E "s/(^| )($(date +%-d))( |$)/\1\x1b[1;7m\2\x1b[0m\3/" | centre 20 8
            rest 600
        done ;;
    *) echo "usage: showcase-pane.sh fetch|clock|cal" >&2; exit 2 ;;
esac
