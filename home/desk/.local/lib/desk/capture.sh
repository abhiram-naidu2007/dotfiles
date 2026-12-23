#!/bin/bash
# Screenshots and screen recordings.
#   desk capture shot area|window|screen|annotate   -> ~/Pictures/shot-<time>.png, also on the clipboard
#   desk capture rec area|screen [sound]   start recording -> ~/Videos/rec-<time>.mp4 (sound = what the speakers play)
#   desk capture rec stop                  stop it (also: click the red REC pill on the bar)
#   desk capture rec toggle                stop if recording, else select an area and start
#   desk capture text                      read the text in a dragged area onto the clipboard
#   desk capture zoom                      freeze the screen and zoom in: wheel or + / -, drag, Esc
#   desk capture menu                      all of the above as tiles
# grim and slurp; recordings go through loka's record.sh (wf-recorder). Area: drag a rectangle;
# Esc or right click cancels.
. "$HOME/.cache/theme/colors.sh" 2>/dev/null
DESK="$HOME/.local/bin/desk"
REC="$HOME/dotfiles/src/loka/scripts/record.sh"
# the screen in front, for grim and wf-recorder (empty: all of them / the first one)
output() { niri msg -j focused-output 2>/dev/null | jq -r '.name // empty'; }

full_window() {
  [ "$(niri msg -j focused-window 2>/dev/null | jq -r '.layout.window_size | join("x")')" = "$("$DESK" size)" ]
}

# x y w h of a dragged rectangle; the frame is 2 px in the accent colour
select_area() {
  slurp -w 1 -c "${accent:-#e4e4e4}ff" -b '#00000030' -f '%x %y %w %h' 2>/dev/null
}

shot() {
  local f geom x y w h
  mkdir -p "$HOME/Pictures"
  f="$HOME/Pictures/shot-$(date +%F_%H-%M-%S).png"
  case "$1" in
    area)   geom=$(select_area) || exit 0               # Esc or right click: nothing happens
            read -r x y w h <<< "$geom"
            [ -n "$w" ] && [ "$w" -gt 2 ] || exit 0
            sleep 0.15                                   # let the selection frame leave the screen
            grim -g "${x},${y} ${w}x${h}" "$f" ;;
    annotate) local full=()
              full_window && full=(--app-id com.gabm.satty.full)
              geom=$(select_area) || exit 0
              read -r x y w h <<< "$geom"
              [ -n "$w" ] && [ "$w" -gt 2 ] || exit 0
              sleep 0.15
              grim -g "${x},${y} ${w}x${h}" - | satty "${full[@]}" --filename - --output-filename "$f"
              exit 0 ;;
    # niri draws the window alone, without what covers it; it copies the shot and tells loka,
    # which shows it and plays the shutter
    window) niri msg action screenshot-window --path "$f" >/dev/null || exit 1
            exit 0 ;;
    *)      o=$(output); grim ${o:+-o "$o"} "$f" ;;
  esac || exit 1
  "$DESK" copy image/png < "$f"
  notify-send -a capture -t 3500 -i "$f" -h string:sound-name:screen-capture "Screenshot" "on the clipboard · ${f/#$HOME/\~}"
}

text() {
  local geom x y w h t
  command -v tesseract >/dev/null || { notify-send -u critical -a capture "Text reader is not installed" "sudo apt install tesseract-ocr"; exit 1; }
  geom=$(select_area) || exit 0
  read -r x y w h <<< "$geom"
  [ -n "$w" ] && [ "$w" -gt 2 ] || exit 0
  sleep 0.15
  t=$(grim -s 2 -g "${x},${y} ${w}x${h}" - | tesseract - - -l eng --psm 6 2>/dev/null | sed -e 's/[[:space:]]*$//' -e '/./,$!d')
  [ -n "$t" ] || { notify-send -a capture -t 2500 "No text found"; exit 0; }
  printf %s "$t" | "$DESK" copy
  notify-send -a capture -t 3000 "Text copied" "${t:0:120}"
}

zoom() {
  local o; o=$(output)
  grim ${o:+-o "$o"} - | swayimg -f --class=desk-zoom -c 'info.show=no' -
}

# Recording is loka's recorder (record.sh), so the bar's REC pill, pause and stop work on it too.
recording() {
  local st
  [ -x "$REC" ] || return 1
  st=$("$REC" status 2>/dev/null) || return 1
  [ -n "$st" ] && [ "$st" != idle ]
}

rec_stop() {
  recording || return 0
  local f
  f=$("$REC" stop 2>/dev/null | tail -1)
  [ -n "$f" ] || return 0
  printf %s "$f" | "$DESK" copy
  notify-send -a capture -t 5000 -i video-x-generic -h boolean:suppress-sound:true "Recording saved" "${f/#$HOME/\~}  ($(du -h "$f" 2>/dev/null | cut -f1))
path is on the clipboard"
}

# rec_start area|screen [sound]: sound = what the speakers play
rec_start() {
  recording && { rec_stop; return; }
  local where sys=0
  [ "$1" = area ] && where=area || where=$(output)
  [ "$2" = sound ] && sys=1
  # record.sh says itself when it cannot start (too small, no encoder); Esc just returns
  "$REC" start 30 "$HOME/Videos" "$sys" 0 "" "$where" >/dev/null 2>&1 || exit 0
  notify-send -a capture -t 2500 -i media-record -h boolean:suppress-sound:true "Recording" "click REC on the bar, or Super+Ctrl+R, to stop"
}

menu() {
  local choice
  tile() { printf "<span font='JetBrainsMono Nerd Font 24'>%s</span>\n%s" "$1" "$2"; }
  if recording; then
    choice=$(printf '%s\0' "$(tile 󰙧 'stop recording')" | rofi -dmenu -sep '\0' -eh 4 -markup-rows -i -format i -theme tiles -theme-str 'window {width: 240px;} listview {columns: 1;}' -mesg "recording…")
    [ "$choice" = 0 ] && rec_stop
    return
  fi
  choice=$(printf '%s\0' "$(tile 󰆞 area)" "$(tile 󰏫 annotate)" "$(tile 󰖯 window)" "$(tile 󰍹 screen)" "$(tile 󰻃 'record area')" "$(tile 󰕧 'record screen')" "$(tile 󰕾 'record + sound')" "$(tile 󰊄 'copy text')" \
    | rofi -dmenu -sep '\0' -eh 4 -markup-rows -i -format i -theme tiles -theme-str 'window {width: 1200px;} listview {columns: 8;}' -mesg "capture: pictures go to ~/Pictures and the clipboard, recordings to ~/Videos")
  sleep 0.25                                             # the menu fades out first
  case "$choice" in
    0) shot area ;; 1) shot annotate ;; 2) shot window ;; 3) shot screen ;;
    4) rec_start area ;; 5) rec_start screen ;; 6) rec_start screen sound ;; 7) text ;;
  esac
}

case "$1" in
  shot) shot "${2:-screen}" ;;
  rec)  case "${2:-toggle}" in
          stop)   rec_stop ;;
          toggle) if recording; then rec_stop; else rec_start area; fi ;;
          *)      rec_start "$2" "$3" ;;
        esac ;;
  menu) menu ;;
  text) text ;;
  zoom) zoom ;;
  *)    sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'; exit 1 ;;
esac
