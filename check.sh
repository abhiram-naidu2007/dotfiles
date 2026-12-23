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
    # SC2154 (a variable never assigned) stays on: the few that come from the palette file say so
    shellcheck -S warning -e SC1090,SC1091,SC2254 "${f[@]}"
}

check_py() {
    local p f=()
    while IFS= read -r p; do [ -f "$p" ] && f+=("$p"); done < <({ git ls-files '*.py'; files_with_shebang '^#!.*python'; } | sort -u)
    [ ${#f[@]} -eq 0 ] && return 0
    ruff check --no-cache --isolated --select E9,F --output-format concise "${f[@]}" || return 1
    # Also syntax-check Python snippets embedded in bash scripts (e.g. loka-zapfast)
    python3 -I - <<'PY'
import ast, re, sys
from pathlib import Path
bad = 0
for p in sorted(Path("home").rglob("*")):
    if not p.is_file() or "__pycache__" in p.parts: continue
    txt = p.read_text(errors="ignore")
    if not txt.startswith("#!/bin/bash") and not txt.startswith("#!/bin/sh"): continue
    for m in re.finditer(r"python3\s+(?:-I\s+)?-c\s+'([^']+)'", txt):
        try:
            ast.parse(m.group(1), filename=str(p))
        except SyntaxError as e:
            print(f"{p}: embedded python syntax error: {e}")
            bad = 1
sys.exit(bad)
PY
}

check_rust() {
    local m prof=(--release)
    # A commit checks in the debug profile: incremental, seconds instead of a fat-LTO release
    # build. make check (and dots doctor) still check the release build that is installed.
    [ "$mode" = staged ] && prof=()
    # the flags install.sh and make e2e build with, so they all share one build cache
    export RUSTFLAGS="${RUSTFLAGS:--C target-cpu=native}"
    for m in src/loka/shell src/evry; do
        cargo clippy --quiet "${prof[@]}" --manifest-path "$m/Cargo.toml" -- -D warnings || return 1
    done
    cargo test --quiet "${prof[@]}" --manifest-path src/loka/shell/Cargo.toml >/dev/null || return 1
}

check_c() {
    local flags=()
    read -r -a flags < <(pkg-config --cflags gio-2.0)
    gcc -fsyntax-only -Wall -Wextra -Werror src/limusic/rice.c "${flags[@]}"
}

# ~/REL is there, or a stow package in this repo links it there (a file added in this commit)
provided() {
    local rel=${1#"$HOME"/} pkg
    [ -e "$1" ] && return 0
    for pkg in home/*/; do [ -e "$pkg$rel" ] && return 0; done
    return 1
}

check_niri() {
    local p missing=0
    # the config parser is niri itself: until `./install.sh wayland` has run, only the paths are checked
    if command -v niri >/dev/null; then
        niri validate -c home/niri/.config/niri/config.kdl || return 1
    fi
    while IFS= read -r p; do
        p=${p/#\~/$HOME}
        provided "$p" || { echo "niri config points at a missing file: $p"; missing=1; }
    # comments and optional includes (files Settings writes later) may name files not made yet
    done < <(grep -vE '^\s*//|optional=true' home/niri/.config/niri/config.kdl | grep -oE '[~]/[A-Za-z0-9_./-]+' | grep -vE '^~/(\.cache|Pictures)/' | sort -u)
    return $missing
}

check_systemd() {
    local tmp d
    tmp=$(mktemp -d)
    cp home/systemd/.config/systemd/user/*.service home/systemd/.config/systemd/user/*.timer "$tmp"/
    for d in home/systemd/.config/systemd/user/*.d; do
        [ -d "$d" ] && cp -r "$d" "$tmp"/
    done
    sed -i "s#%h#$HOME#g" "$tmp"/* "$tmp"/*.d/* 2>/dev/null || true
    systemd-analyze --user verify "$tmp"/*.service "$tmp"/*.timer 2>&1 | grep -F "$tmp" && { rm -rf "$tmp"; return 1; }
    rm -rf "$tmp"
}

check_nvim() {
    local out
    out=$(XDG_CONFIG_HOME="$DOT/home/nvim/.config" nvim --headless \
        "+lua local ok, e = pcall(function() require('lazy').load({ plugins = vim.tbl_keys(require('lazy.core.config').plugins) }) end) if not ok then io.stderr:write(e .. '\\n') end" \
        "+lua if vim.v.errmsg ~= '' then io.stderr:write(vim.v.errmsg .. '\\n') end" +qa 2>&1)
    [ -z "$out" ] || { printf '%s\n' "$out"; return 1; }
}

check_lua() {
    local s
    s=$(command -v stylua || echo "$HOME/.local/share/nvim/mason/bin/stylua")
    "$s" --check home/nvim/.config/nvim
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

touched '\.sh$|/bin/|/lib/|/scripts/|install\.sh' && stage shell check_sh
touched '\.py$|/bin/' && stage python check_py
touched '^src/(loka/shell|evry)/.*\.(rs|toml)$|^src/theme/worlds\.json$' && stage rust check_rust
touched '\.c$' && stage c check_c
touched '^home/niri/' && stage niri check_niri
touched '^home/systemd/' && stage systemd check_systemd
touched '^home/nvim/.*\.lua$' && stage lua check_lua
touched '^home/nvim/' && stage nvim check_nvim
touched '^install\.sh$|^home/' && stage install check_install
[ "$mode" = staged ] || stage speed check_speed
[ "$mode" = staged ] && stage size check_size
[ "$mode" = staged ] && stage paths check_paths
stage secrets check_secrets
exit $fail