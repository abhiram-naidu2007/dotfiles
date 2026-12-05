export PATH="$HOME/.local/bin:$PATH"
export CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1
[ -f ~/.bashrc.local ] && . ~/.bashrc.local

case $- in
  *i*) ;;
  *) return ;;
esac

[ -f ~/.local/share/blesh/ble.sh ] && . ~/.local/share/blesh/ble.sh --attach=none

HISTCONTROL=ignoreboth:erasedups
HISTSIZE=100000
HISTFILESIZE=200000
shopt -s histappend checkwinsize autocd cdspell dirspell globstar
[ -x /usr/bin/lesspipe ] && eval "$(SHELL=/bin/sh lesspipe)"
if ! shopt -oq posix && [ -f /usr/share/bash-completion/bash_completion ]; then
  . /usr/share/bash-completion/bash_completion
fi

__rice_file=~/.config/bash/rice.sh
__rice_mark=${XDG_RUNTIME_DIR:-/tmp}/rice-bash.$$
__rice_load() {
  [ -f "$__rice_file" ] && . "$__rice_file"
  : >"$__rice_mark" 2>/dev/null
}
__rice_check() {
  [[ $__rice_file -nt $__rice_mark ]] && __rice_load
}
__rice_load
trap 'rm -f "$__rice_mark"' EXIT

eval "$(starship init bash)"
eval "$(zoxide init bash --cmd cd)"
eval "$(fzf --bash)"
PROMPT_COMMAND="__rice_check${PROMPT_COMMAND:+;$PROMPT_COMMAND}"

__abbr() {
  if [[ ${BLE_VERSION-} ]]; then ble-sabbrev "$1=$2"; else alias "$1=$2"; fi
}
__abbr ls 'eza --icons --group-directories-first'
__abbr ll 'eza -lah --icons --git --group-directories-first'
__abbr lt 'eza --tree --level=2 --icons'
__abbr cat 'batcat'
__abbr gs 'git status'
__abbr gd 'git diff'
__abbr gl 'git log --oneline -15'
__abbr gc 'git commit'
__abbr gamend 'git commit --amend --no-edit'
__abbr .. 'cd ..'
__abbr cdots 'cd ~/dotfiles'
__abbr z 'cd'
__abbr zi 'cdi'
__abbr theme 'rice'
__abbr pdf 'zathura'

ev() {
  local out key line path
  out=$(fzf --disabled --query "$*" --delimiter '\t' --with-nth '{6} {2}' --prompt '󰈞  ' \
    --header 'pdf: img: dir: ext:rs notes/   ⏎ open  M-⏎ cd  ^O edit  ^Y copy' \
    --bind 'start:reload:evry --tsv -l 300 -- {q}' --bind 'change:reload:evry --tsv -l 300 -- {q}' \
    --preview 'rice-preview {2}' --preview-window 'right,50%' --height 100% \
    --expect 'alt-enter,ctrl-o,ctrl-y') || return
  key=${out%%$'\n'*}
  line=${out#*$'\n'}
  [[ $line == "$out" || -z $line ]] && return
  IFS=$'\t' read -r _ path _ <<<"$line"
  case $key in
    alt-enter)
      [[ -d $path ]] || path=$(dirname -- "$path")
      cd -- "$path" ;;
    ctrl-o) nvim -- "$path" ;;
    ctrl-y) printf %s "$path" | xclip -selection clipboard ;;
    *) evry open "$path" >/dev/null 2>&1 & disown ;;
  esac
}

t() {
  if [[ $# -gt 0 ]]; then sesh connect "$*"; return; fi
  local s
  s=$(sesh list --icons | fzf --ansi --no-sort --prompt 'session > ' --height 80% \
    --preview 'sesh preview {}' --preview-window right:55%) || return
  sesh connect "$s"
}

gsync() {
  git rev-parse --abbrev-ref --symbolic-full-name @{upstream} >/dev/null || return
  git fetch --prune && git rebase @{upstream}
}

gfixup() {
  local c
  c=$(git log --format='%h %s' -n 50 | fzf --no-sort --prompt 'fixup into > ') || return
  git commit --fixup "${c%% *}"
}

gria() {
  local c
  c=$(git log --format='%h %s' -n 50 | fzf --no-sort --prompt 'rebase from > ') || return
  git rebase -i --autosquash "${c%% *}^"
}

grecent() {
  git for-each-ref --sort=-committerdate refs/heads/ --format='%(committerdate:relative)%09%(refname:short)' | column -t -s $'\t'
}

ggone() {
  local b
  b=$(git branch -vv | awk '/: gone]/ && $1 != "*" {print $1}')
  [[ -n $b ]] || { echo "no branches whose remote is gone"; return; }
  echo "$b"
  read -rp "delete these branches? [y/N] " a
  [[ $a == [yY] ]] && git branch -d $b
}

pokefetch() {
  local sprite
  sprite=$(rice-greet --path)
  if [[ -n $sprite ]]; then fastfetch --file-raw "$sprite" "$@"; else fastfetch "$@"; fi
}

command -v rice-greet >/dev/null && rice-greet "$COLUMNS"

[[ ${BLE_VERSION-} ]] && ble-attach
