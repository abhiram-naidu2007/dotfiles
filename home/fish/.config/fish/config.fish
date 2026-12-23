status is-interactive; or exit

fish_add_path -gP ~/.local/bin
set -g fish_greeting
set -q EDITOR; or set -gx EDITOR nvim
if command -q batcat
    set -gx MANPAGER "sh -c 'col -bx | batcat -l man -p'"
    set -gx MANROFFOPT -c
end
test -f ~/.config/lazygit/theme.yml; and set -gx LG_CONFIG_FILE ~/.config/lazygit/config.yml,$HOME/.config/lazygit/theme.yml

command -q rice-greet; and rice-greet $COLUMNS

function __rice_load
    test -f ~/.config/fish/rice.fish; or return
    source ~/.config/fish/rice.fish
    set -g __rice_time (path mtime ~/.config/fish/rice.fish)
end
function __rice_check --on-event fish_prompt
    set -l now (path mtime ~/.config/fish/rice.fish)
    test "$now" = "$__rice_time"; or __rice_load
end
__rice_load

function __init
    set -l bin (command -s $argv[1]); or return 0
    set -l f ~/.cache/fish-init/(string replace -ar '[^A-Za-z0-9]' _ "$argv").fish
    if not test -s $f; or test $bin -nt $f
        mkdir -p ~/.cache/fish-init
        $argv >$f.tmp 2>/dev/null; and mv $f.tmp $f
    end
    source $f
end
__init starship init fish --print-full-init
__init zoxide init fish --cmd cd
__init fzf --fish
__init atuin init fish --disable-up-arrow
functions -e __init

alias ls 'eza --icons --group-directories-first'
alias ll 'eza -lah --icons --git --group-directories-first'
alias l 'eza --icons --group-directories-first'
alias lt 'eza --tree --level=2 --icons'
alias cat batcat

abbr -a gs git status
abbr -a gd git diff
abbr -a gl git log --oneline -15
abbr -a gc git commit
abbr -a gamend git commit --amend --no-edit
abbr -a cdots cd ~/dotfiles
abbr -a z cd
abbr -a zi cdi
abbr -a theme rice
abbr -a pdf zathura

function __last_command
    echo $history[1]
end
function __last_word
    string split -n ' ' -- $history[1] | tail -1
end
abbr -a !! --position anywhere --function __last_command
abbr -a '!$' --position anywhere --function __last_word

bind ctrl-backspace backward-kill-word
bind ctrl-p history-prefix-search-backward
bind ctrl-n history-prefix-search-forward

function t -d 'tmux session per project'
    if set -q argv[1]
        sesh connect "$argv"
        return
    end
    set -l s (sesh list --icons | fzf --ansi --no-sort --prompt 'session > ' --height 80% --preview 'sesh preview {}' --preview-window right:55%); or return
    sesh connect "$s"
end

function ev -d 'find any file, with a preview'
    set -l out (fzf --disabled --query "$argv" --delimiter '\t' --with-nth '{6} {2}' --prompt '󰈞  ' \
        --header 'pdf: img: dir: ext:rs notes/   ⏎ open  M-⏎ cd  ^O edit  ^Y copy' \
        --bind 'start:reload:evry --tsv -l 300 -- {q}' --bind 'change:reload:evry --tsv -l 300 -- {q}' \
        --preview 'rice-preview {2}' --preview-window 'right,50%' --height 100% \
        --expect 'alt-enter,ctrl-o,ctrl-y'); or return
    set -q out[2]; or return
    set -l path (string split \t -- $out[2])[2]
    switch "$out[1]"
        case alt-enter
            test -d "$path"; or set path (path dirname -- $path)
            cd $path
        case ctrl-o
            nvim -- $path
        case ctrl-y
            printf %s "$path" | wl-copy
        case '*'
            evry open $path >/dev/null 2>&1 &
            disown
    end
end

function conda -d 'loads conda on first use'
    set -l bin ~/miniconda3/bin/conda
    test -x $bin; or begin
        echo 'conda is not installed' >&2
        return 127
    end
    functions -e conda
    $bin shell.fish hook | source
    conda $argv
end

for f in gsync gfixup gria grecent ggone pokefetch
    function $f --inherit-variable f
        env RICE_GREET=0 bash -ic "$f \"\$@\"" $f $argv
    end
end
