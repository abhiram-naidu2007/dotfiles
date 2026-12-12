#!/bin/bash
# rofi mode "help" (the Keys tab): every key and command of this desktop in one searchable list.
# Opened by Super+/ and by F1 in zathura (already filtered to zathura).
#   desktop rows come straight from the niri config: each bind with a hotkey-overlay-title
#   the rest from ~/.local/share/rice/keys.tsv:  section <tab> keys <tab> what
# Type a section name (desktop keyboard launcher files bar terminal tmux git gh nvim zathura browser) to see only that part.
[ "${ROFI_RETV:-0}" = 0 ] || exit 0          # Enter on a row just closes the list
printf '\0markup-rows\x1ftrue\n'
printf '\0message\x1f<b>keys and commands</b>   type to filter: desktop keyboard launcher files bar terminal tmux git gh nvim zathura browser\n'
{
  awk '
    match($0, /hotkey-overlay-title="([^"]+)"/, t) {
      k=$0; sub(/^[[:space:]]+/, "", k); sub(/[[:space:]].*/, "", k)
      gsub(/Mod\+/, "Super+", k); sub(/Return/, "Enter", k); sub(/Escape/, "Esc", k)
      print "desktop\t" k "\t" t[1]
    }' "$HOME/.config/niri/config.kdl"
  cat "$HOME/.local/share/rice/keys.tsv" 2>/dev/null
} | awk -F'\t' '
  function esc(s) { gsub(/&/, "\\&amp;", s); gsub(/</, "\\&lt;", s); gsub(/>/, "\\&gt;", s); return s }
  NF == 3 { printf "<span font_family=\"OpenMono Nerd\" size=\"small\" alpha=\"55%%\">%-9s</span> <span font_family=\"OpenMono Nerd\"><b>%s</b></span>\r<span size=\"small\" alpha=\"72%%\">%s</span>\n", $1, esc($2), esc($3) }'
