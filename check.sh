#!/bin/bash
set -uo pipefail
cd "$(dirname "$0")" || exit 1
DOT=$PWD
mode=${1:-all}
fail=0
staged=
[ "$mode" = staged ] && staged=$(git diff --cached --name-only --diff-filter=ACMR)

touched() {
    [ "$mode" != staged ] && return 0
    grep -qE "$1" <<<"$staged"
}

stage() {
    local name=$1; shift
    local t0 out rc ms
    t0=${EPOCHREALTIME/./}
    out=$("$@" 2>&1); rc=$?
    ms=$(( (${EPOCHREALTIME/./} - t0) / 1000 ))
    if [ $rc -eq 0 ]; then
        printf '\e[32mok\e[0m    %-10s %5d ms\n' "$name" "$ms"
    else
        printf '\e[31mFAIL\e[0m  %-10s %5d ms\n%s\n' "$name" "$ms" "$(tail -40 <<<"$out")"
        fail=1
    fi
}

files_with_shebang() {
    git ls-files | while IFS= read -r f; do
        [ -f "$f" ] && head -c 64 "$f" | head -1 | grep -qE "$1" && printf '%s\n' "$f"
    done
    return 0
}

check_sh() {
    mapfile -t f < <(files_with_shebang '^#!.*(ba|da)?sh( |$)')
    shellcheck -S warning -e SC1090,SC1091,SC2154,SC2254 "${f[@]}"
}

check_py() {
    mapfile -t f < <({ git ls-files '*.py'; files_with_shebang '^#!.*python'; } | sort -u)
    [ ${#f[@]} -eq 0 ] && return 0
    ruff check --no-cache --isolated --select E9,F --output-format concise "${f[@]}"
}

check_rust() {
    local m
    for m in loka/shell evry hop; do
        cargo clippy --quiet --release --manifest-path "$m/Cargo.toml" -- -D warnings || return 1
    done
    cargo test --quiet --release --manifest-path hop/Cargo.toml >/dev/null || return 1
}

check_c() {
    gcc -fsyntax-only -Wall -Wextra -Werror mochi/mochi.c mathwall/mathwall.c mathwall/curtain.c
}

# ~/REL is there, or a stow package in this repo links it there (a file added in this commit)
provided() {
    local rel=${1#"$HOME"/} pkg
    [ -e "$1" ] && return 0
    for pkg in */; do [ -e "$pkg$rel" ] && return 0; done
    return 1
}

check_i3() {
    local p missing=0
    i3 -C -c i3/.config/i3/config || return 1
    while IFS= read -r p; do
        p=${p/#\~/$HOME}
        provided "$p" || { echo "i3 config points at a missing file: $p"; missing=1; }
    done < <(grep -oE '[~]/[A-Za-z0-9_./-]+' i3/.config/i3/config | sort -u)
    return $missing
}

check_niri() {
    local p missing=0
    # the config parser is niri itself: until `./install.sh wayland` has run, only the paths are checked
    if command -v niri >/dev/null; then
        niri validate -c niri/.config/niri/config.kdl || return 1
    fi
    while IFS= read -r p; do
        p=${p/#\~/$HOME}
        provided "$p" || { echo "niri config points at a missing file: $p"; missing=1; }
    # comments and optional includes (files Settings writes later) may name files not made yet
    done < <(grep -vE '^\s*//|optional=true' niri/.config/niri/config.kdl | grep -oE '[~]/[A-Za-z0-9_./-]+' | grep -vE '^~/(\.cache|Pictures)/' | sort -u)
    return $missing
}

check_picom() {
    local out
    out=$(timeout 5 picom --config picom/.config/picom/picom.conf --diagnostics 2>&1)
    ! grep -iE 'error|unknown|invalid|failed to' <<<"$out"
}

check_systemd() {
    local tmp
    tmp=$(mktemp -d)
    cp systemd/.config/systemd/user/*.service systemd/.config/systemd/user/*.timer "$tmp"/
    sed -i "s#%h#$HOME#g" "$tmp"/*
    systemd-analyze --user verify "$tmp"/* 2>&1 | grep -F "$tmp" && { rm -rf "$tmp"; return 1; }
    rm -rf "$tmp"
}

check_nvim() {
    local out
    out=$(XDG_CONFIG_HOME="$DOT/nvim/.config" nvim --headless \
        "+lua local ok, e = pcall(function() require('lazy').load({ plugins = vim.tbl_keys(require('lazy.core.config').plugins) }) end) if not ok then io.stderr:write(e .. '\\n') end" \
        "+lua if vim.v.errmsg ~= '' then io.stderr:write(vim.v.errmsg .. '\\n') end" +qa 2>&1)
    [ -z "$out" ] || { printf '%s\n' "$out"; return 1; }
}

check_lua() {
    local s
    s=$(command -v stylua || echo "$HOME/.local/share/nvim/mason/bin/stylua")
    "$s" --check nvim/.config/nvim
}

check_size() {
    local f big=0 known
    # blobs already in HEAD: a renamed or moved file adds nothing
    known=$(git ls-tree -r HEAD 2>/dev/null | awk '{print $3}')
    while IFS= read -r f; do
        [ -f "$f" ] && [ "$(stat -c %s "$f")" -gt 1048576 ] || continue
        grep -qxF "$(git hash-object "$f")" <<<"$known" && continue
        echo "$f is over 1 MB: keep it out of git (or commit with --no-verify)"; big=1
    done <<<"$staged"
    return $big
}

check_paths() {
    local bad
    bad=$(grep -E "^'|(^|/)(tmp|scratchpad)/" <<<"$staged")
    [ -z "$bad" ] || { echo "temp files staged: $bad"; return 1; }
}

check_install() {
    local tmp broken
    tmp=$(mktemp -d)
    HOME=$tmp ./install.sh link >/dev/null || { rm -rf "$tmp"; return 1; }
    broken=$(find "$tmp" -xtype l)
    git config core.hooksPath .githooks
    rm -rf "$tmp"
    [ -z "$broken" ] || { echo "broken links: $broken"; return 1; }
}

budget() {
    local name=$1 limit=$2; shift 2
    local best=999999 t0 dt
    for _ in 1 2 3 4 5; do
        t0=$(date +%s%N); "$@" >/dev/null 2>&1; dt=$(( ($(date +%s%N) - t0) / 1000000 ))
        [ $dt -lt $best ] && best=$dt
    done
    echo "$name best of 5: ${best} ms (limit ${limit} ms)"
    [ $best -le "$limit" ]
}

check_speed() {
    budget "bash -i" 150 bash -ic exit || return 1
    budget "nvim" 80 nvim --headless +qa || return 1
}

check_secrets() {
    command -v gitleaks >/dev/null || { echo "gitleaks missing: GOBIN=~/.local/bin go install github.com/zricethezav/gitleaks/v8@latest"; return 1; }
    if [ "$mode" = staged ]; then gitleaks git --pre-commit --staged --redact --no-banner
    else gitleaks git --redact --no-banner --log-opts=-50; fi
}

touched '\.sh$|/bin/|/scripts/|install\.sh|lockscreen|rice/' && stage shell check_sh
touched '\.py$|/bin/' && stage python check_py
touched '^(loka/shell|evry|hop)/.*\.(rs|toml)$' && stage rust check_rust
touched '\.c$' && stage c check_c
touched '^i3/' && stage i3 check_i3
touched '^picom/' && stage picom check_picom
touched '^niri/' && stage niri check_niri
touched '^systemd/' && stage systemd check_systemd
touched '^nvim/.*\.lua$' && stage lua check_lua
touched '^nvim/' && stage nvim check_nvim
touched '^install\.sh$|^[a-z0-9]+/\.' && stage install check_install
[ "$mode" = staged ] || stage speed check_speed
[ "$mode" = staged ] && stage size check_size
[ "$mode" = staged ] && stage paths check_paths
stage secrets check_secrets
exit $fail