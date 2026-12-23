export PATH="$HOME/.local/bin:$PATH"
[ -f ~/.bashrc.local ] && . ~/.bashrc.local
# Deduplicate PATH entries accumulated across nested shells
__dedup_path() {
  local old="$PATH:" new="" p
  while [[ -n $old ]]; do
    p=${old%%:*}; old=${old#*:}
    [[ -n $p && ":$new:" != *":$p:"* ]] && new="${new:+$new:}$p"
  done
  PATH=$new
}
__dedup_path
unset -f __dedup_path

case $- in
  *i*) ;;
  *) return ;;
esac

export CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1

shopt -s checkwinsize
(:)
[[ ${RICE_GREET-1} == 1 ]] && command -v rice-greet >/dev/null && rice-greet "$COLUMNS"

HISTCONTROL=ignoreboth:erasedups
HISTSIZE=100000
HISTFILESIZE=200000
shopt -s histappend checkwinsize autocd cdspell dirspell globstar
if [ -x /usr/bin/lesspipe ]; then
  export LESSOPEN="| /usr/bin/lesspipe %s" LESSCLOSE="/usr/bin/lesspipe %s %s"
fi
export EDITOR="${EDITOR:-nvim}"
command -v batcat >/dev/null && export MANPAGER="sh -c 'col -bx | batcat -l man -p'" MANROFFOPT=-c
[ -f ~/.config/lazygit/theme.yml ] && export LG_CONFIG_FILE="$HOME/.config/lazygit/config.yml,$HOME/.config/lazygit/theme.yml"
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
  local st=$?
  [[ $__rice_file -nt $__rice_mark ]] && __rice_load
  return "$st"
}
__rice_load
trap 'rm -f "$__rice_mark"' EXIT

__uuid7() {
  local u ms=${EPOCHREALTIME/[.,]/}
  read -r u </proc/sys/kernel/random/uuid
  u=${u//-/}
  printf '%012x7%s' "$((ms / 1000))" "${u:13}"
}

__init() {
  local bin f
  bin=$(type -P "$1") || return 0
  f="$*"
  f="${XDG_CACHE_HOME:-$HOME/.cache}/bash-init/${f//[^A-Za-z0-9]/_}.bash"
  if [[ ! -s $f || $bin -nt $f ]]; then
    mkdir -p "${f%/*}" && "$@" > "$f.tmp" 2>/dev/null && mv "$f.tmp" "$f"
    [[ $1 == atuin && -s $f ]] && sed -i 's/=\$(atuin uuid)/=${ __uuid7; }/' "$f"
  fi
  . "$f"
}
__init starship init bash --print-full-init
__init zoxide init bash --cmd cd
__init fzf --bash
__init atuin init bash --disable-up-arrow
unset -f __init
PROMPT_COMMAND="__rice_check${PROMPT_COMMAND:+;$PROMPT_COMMAND}"

__abbr() {
  alias "$1=$2"
}
alias ls='eza --icons --group-directories-first'
alias ll='eza -lah --icons --git --group-directories-first'
alias l='eza --icons --group-directories-first'
alias lt='eza --tree --level=2 --icons'
alias cat='batcat'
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
    ctrl-y) printf %s "$path" | wl-copy ;;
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
  local c h
  c=$(git log --format='%h %s' -n 50 | fzf --no-sort --prompt 'rebase from > ') || return
  h=${c%% *}
  if git rev-parse --verify -q "${h}^" >/dev/null; then
    git rebase -i --autosquash "${h}^"
  else
    git rebase -i --autosquash --root
  fi
}

grecent() {
  git for-each-ref --sort=-committerdate refs/heads/ --format='%(committerdate:relative)%09%(refname:short)' | column -t -s $'\t'
}

ggone() {
  local -a b
  mapfile -t b < <(git branch -vv | awk '/: gone]/ && $1 != "*" && $1 != "+" {print $1}')
  [[ ${#b[@]} -gt 0 ]] || { echo "no branches whose remote is gone"; return; }
  printf '%s\n' "${b[@]}"
  read -rp "delete these branches? [y/N] " a
  [[ $a == [yY] ]] && git branch -d -- "${b[@]}"
}

pokefetch() {
  local sprite
  sprite=$(rice-greet --path)
  if [[ -n $sprite ]]; then fastfetch --file-raw "$sprite" "$@"; else fastfetch "$@"; fi
}
