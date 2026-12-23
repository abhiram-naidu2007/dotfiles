#!/bin/bash
# Idempotent setup. Usage: ./install.sh [--dry-run] <step...>
#   packages  apt + uv packages                          (sudo)
#   link      back up clashing files, then stow every package in home/ into ~
#   build     compile evry (file search + rofi tabs), limusic (rice.so), loka, lekha (Notes, if ~/lekha exists); Neovim plugins
#   tools     atuin delta satty limusic, pinned          (no sudo)
#   extras    Pokémon terminal sprites, a first set of mathematical wallpapers
#   theme     generate colours from the current wallpaper
#   user      default apps, the evry index timer, power profiles (no sudo)
#   system    SDDM + Dog Samurai theme, keyd (Caps Lock and the Right Alt layer)   (sudo)
#   memory    zswap + 16 GB swap file, swap tuning, memory kept for the desktop: no more frozen desktop   (sudo)
#   wayland   niri, the desktop, built from pinned sources, and its Wayland tools  (sudo)
#   tune      boot 5 s faster, fewer idle wakeups, no crash reports sent to Ubuntu   (sudo)
#   network   Wired behind Wi-Fi, Personal Hotspot beside Wi-Fi, Tailscale on/off from loka  (sudo)
#   all       packages wayland link build tools extras theme user system memory
set -euo pipefail
DOT="$(cd "$(dirname "$0")" && pwd)"
STOW_PKGS=(apps atuin bash desk fastfetch fish flow fontconfig ghostty git gtk lazygit niri nvim rice rofi systemd thunar tmux zathura)
APT_PKGS=(rofi starship stow fonts-inter
          policykit-1-gnome brightnessctl playerctl ffmpeg obs-studio network-manager-gnome
          btop cava ncal fastfetch fish gawk
          imagemagick libnotify-bin iw feh swayimg loupe engrampa kdeconnect
          pipewire-pulse wireplumber pavucontrol blueman
          papirus-icon-theme gnome-themes-extra thunar thunar-volman
          bubblewrap desktop-file-utils
          python3-gi gir1.2-adw-1 gir1.2-nm-1.0
          zathura zathura-pdf-poppler zathura-djvu zathura-cb poppler-utils
          fzf bat eza zoxide chafa qalc jq golang-go ninja-build
          rofi-dev libglib2.0-dev libcairo2-dev libegl-dev libgl-dev build-essential lazygit
          libfreetype-dev libharfbuzz-dev libfontconfig-dev libicu-dev libpng-dev libgles-dev
          python3-numpy python3-pil python3-cairo python3-venv
          fonts-dejavu-core fonts-noto-cjk fonts-noto-color-emoji)
# Not in apt: JetBrainsMono Nerd Font (mono + icons), ghostty, thorium, cargo (rustup.rs, for evry and loka),
# catppuccin-mocha-peach-cursors (~/.icons, Prism world)
DRY=0
# Every download is pinned: a file by its SHA-256, a git repository by commit, a tool by version.
# To update one, change the version and its hash or commit together.
NVIM_VERSION=0.13.0
NVIM_SHA256=c5729f72f4e1928b5a986237f6b9e0751471724734389c3d6110dab857a805a0
ZIG_VERSION=0.17.1   # builds lekha (Notes)
ZIG_SHA256=3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a
TOOLS=(
  "atuin 18.29.0 https://github.com/atuinsh/atuin/releases/download/v18.29.0/atuin-x86_64-unknown-linux-gnu.tar.gz 5cfb3fdd75cbc5ca17c3d709381d67fc2dcc83f34234c957264dad0a15d3cca6 atuin-x86_64-unknown-linux-gnu/atuin"
  "delta 0.25.0 https://github.com/dandavison/delta/releases/download/0.25.0/delta-0.25.0-x86_64-unknown-linux-gnu.tar.gz a2d476b8091d655b8d4b5097935a01849938d16864548ac2cfd4191ebe240752 delta-0.25.0-x86_64-unknown-linux-gnu/delta"
  "satty 0.23.1 https://github.com/Satty-org/Satty/releases/download/v0.23.1/satty-x86_64-unknown-linux-gnu.tar.gz a1de4d34489c6ca4b7b64f40e7dde48c8c2fb8d036b4a31f1e27bf8db97aaeae satty"
)
LIMUSIC_URL=https://github.com/SimoHypers/limusic/releases/download/v1.5.0/limusic_1.5.0_amd64.AppImage
LIMUSIC_SHA256=46eb6f1d59f303a6f347d982b3ff291e572d1c5bdbc571185c68e9d2d2255ed4
SPRITES_COMMIT=5802ff67520be2ff6117a0abc78a08501f6252ad  # printed straight to the terminal
NIRI_COMMIT=8ed0da44d974c32c6877d2f4630c314da0717ecb      # niri v26.04
KBPTR_COMMIT=6191d1725515830b8c51db25b57f9eeceb1565e5     # wl-kbptr v0.4.1 (Super+R: click by letters)
XWS_COMMIT=b83eab900644e4c7c77982ce3d44cb490f0c5e1d       # xwayland-satellite v0.8.3 (X11 apps on niri)
# niri's build needs, then the Wayland tools the desktop uses
WL_PKGS=(libseat-dev libdisplay-info-dev libdbus-1-dev libwayland-dev wayland-protocols libgbm-dev libinput-dev
         libxkbcommon-dev libudev-dev libpango1.0-dev libpipewire-0.3-dev libegl-dev libxcb-cursor-dev clang pkg-config
         xwayland xdg-desktop-portal-gnome xdg-desktop-portal-gtk gnome-keyring
         wl-clipboard grim slurp wtype hyprlock swaylock swayidle swaybg mako-notifier wf-recorder tesseract-ocr)

# Files that were in the way, kept outside the repo so searches in ~/dotfiles never meet them.
BACKUP="${XDG_STATE_HOME:-$HOME/.local/state}/dotfiles/backup"
run() { if [ "$DRY" = 1 ]; then echo "[dry-run] $*"; else "$@"; fi; }

# fetch URL SHA256 OUT: download, and keep the file only if its hash matches
fetch() {
  run curl -fsSL -o "$3" "$1"
  [ "$DRY" = 1 ] && return 0
  if ! printf '%s  %s\n' "$2" "$3" | sha256sum -c --quiet - >/dev/null 2>&1; then
    rm -f "$3"
    echo "install.sh: $1 does not match its pinned SHA-256; nothing installed" >&2
    return 1
  fi
}

# git_at URL COMMIT DIR: that one commit of a repository, with its submodules at their pinned commits
git_at() {
  run git init -q "$3"
  run git -C "$3" remote add origin "$1"
  run git -C "$3" fetch -q --depth 1 origin "$2"
  run git -C "$3" -c advice.detachedHead=false checkout -q FETCH_HEAD
  if [ -f "$3/.gitmodules" ]; then run git -C "$3" submodule update -q --init --recursive --depth 1; fi
}

packages() {
  run sudo apt-get install -y "${APT_PKGS[@]}"
}

# ~/.config/niri/gpu.kdl: niri draws on the GPU the firmware started on (the integrated one),
# named by its PCI path, so the discrete card can stay off. Written only when it changes.
gpu_kdl() {
  local n f="$HOME/.config/niri/gpu.kdl" path='' want
  for n in /sys/class/drm/renderD*; do
    [ "$(cat "$n/device/boot_vga" 2>/dev/null)" = 1 ] || continue
    path="/dev/dri/by-path/pci-$(basename "$(readlink -f "$n/device")")-render"
    [ -e "$path" ] && break
    path=''
  done
  [ -n "$path" ] || return 0
  want=$(printf '// written by install.sh link: render on the boot GPU\ndebug {\n    render-drm-device "%s"\n}' "$path")
  [ "$(cat "$f" 2>/dev/null)" = "$want" ] && return 0
  run mkdir -p "${f%/*}"
  if [ "$DRY" = 1 ]; then echo "[dry-run] write $f ($path)"; else printf '%s\n' "$want" > "$f.tmp" && mv "$f.tmp" "$f"; fi
}

link() {
  local backup pkg f rel target
  backup="$BACKUP/$(date +%F)"
  for pkg in "${STOW_PKGS[@]}"; do
    while IFS= read -r f; do
      rel="${f#"$DOT/home/$pkg/"}"; target="$HOME/$rel"
      if [ -e "$target" ] && [ ! -L "$target" ]; then
        echo "backup: $target"
        run mkdir -p "$backup/$(dirname "$rel")"
        run mv "$target" "$backup/$rel"
      fi
    done < <(find "$DOT/home/$pkg" -type f)
  done
  run stow --no-folding -d "$DOT/home" -t "$HOME" -R "${STOW_PKGS[@]}"
  gpu_kdl
  [ "$(git -C "$DOT" config core.hooksPath)" = .githooks ] || run git -C "$DOT" config core.hooksPath .githooks
}

build() {
  if ! nvim --version 2>/dev/null | head -1 | grep -q "v$NVIM_VERSION"; then
    local tgz; tgz="$(mktemp)"
    run mkdir -p "$HOME/.local/opt"
    fetch "https://github.com/neovim/neovim/releases/download/v$NVIM_VERSION/nvim-linux-x86_64.tar.gz" "$NVIM_SHA256" "$tgz"
    run tar -xzf "$tgz" -C "$HOME/.local/opt"
    run rm -rf "$HOME/.local/opt/nvim-$NVIM_VERSION" "$tgz"
    run mv "$HOME/.local/opt/nvim-linux-x86_64" "$HOME/.local/opt/nvim-$NVIM_VERSION"
    run ln -sfn "$HOME/.local/opt/nvim-$NVIM_VERSION/bin/nvim" "$HOME/.local/bin/nvim"
  fi
  local zig="$HOME/.local/opt/zig-x86_64-linux-$ZIG_VERSION/zig"
  if [ ! -x "$zig" ]; then
    local txz; txz="$(mktemp)"
    run mkdir -p "$HOME/.local/opt"
    fetch "https://ziglang.org/download/$ZIG_VERSION/zig-x86_64-linux-$ZIG_VERSION.tar.xz" "$ZIG_SHA256" "$txz"
    run tar -xJf "$txz" -C "$HOME/.local/opt"
    run rm -f "$txz"
  fi
  # lekha (Notes): ~/.local/bin/lekha, built from its own repo ~/lekha if present
  if [ -f "$HOME/lekha/build.zig" ]; then
    (cd "$HOME/lekha" && run nice "$zig" build -Doptimize=ReleaseFast --prefix "$HOME/.local")
    [ -x "$HOME/lekha/tools/get-pdfium.sh" ] && run "$HOME/lekha/tools/get-pdfium.sh"
  fi
  run env RUSTFLAGS="${RUSTFLAGS:--C target-cpu=native}" make -C "$DOT/src/evry" install      # ~/.local/bin/evry, ~/.local/lib/rofi/{files,calc,search}.so
  run make -C "$DOT/src/limusic" install   # ~/.local/lib/limusic-rice/rice.so (limusic in the desktop colours)
  run "$HOME/.local/bin/evry" index
  # Go checks each module against sum.golang.org, so a pinned version is a pinned build
  if ! command -v wl-kbptr >/dev/null; then
    local kb; kb="$(mktemp -d)"
    git_at https://github.com/moverest/wl-kbptr.git "$KBPTR_COMMIT" "$kb/src"
    run uvx --from meson==1.7.0 meson setup "$kb/build" "$kb/src" --buildtype=release
    run uvx --from meson==1.7.0 meson compile -C "$kb/build"
    run install -Dm755 "$kb/build/wl-kbptr" "$HOME/.local/bin/wl-kbptr"
    run rm -rf "$kb"
  fi
  command -v sesh >/dev/null || run env GOBIN="$HOME/.local/bin" go install github.com/joshmedeski/sesh/v2@v2.39.0
  command -v flow >/dev/null || run env GOBIN="$HOME/.local/bin" go install github.com/programmersd21/flow/cmd/flow@v0.4.2
  command -v gitleaks >/dev/null || run env GOBIN="$HOME/.local/bin" go install github.com/zricethezav/gitleaks/v8@v8.30.1
  command -v shellcheck >/dev/null || run uv tool install 'shellcheck-py==0.11.0.1'
  run env RUSTFLAGS="${RUSTFLAGS:--C target-cpu=native}" cargo build --release --manifest-path "$DOT/src/loka/shell/Cargo.toml"
  run install -m755 "$DOT/src/loka/shell/target/release/loka" "$HOME/.local/bin/loka"
  run "$DOT/home/rice/.local/bin/dots" stamp     # what each program was built from (dots doctor)
  # Neovim: Python debugger through uv; ty/ruff/clangd/lua_ls/tinymist/bashls handle LSP
  [ -x "$HOME/.local/share/nvim/debugpy/bin/python" ] || {
    run uv venv "$HOME/.local/share/nvim/debugpy"
    run uv pip install --python "$HOME/.local/share/nvim/debugpy/bin/python" 'debugpy==1.8.22'
  }
  run nvim --headless "+Lazy! restore" +qa
}

extras() {
  local sprites="$HOME/.local/share/pokemon-colorscripts" art="$HOME/Pictures/wallpapers/mathart" kind
  [ -d "$sprites" ] || git_at https://gitlab.com/phoneybadger/pokemon-colorscripts.git "$SPRITES_COMMIT" "$sprites"
  run mkdir -p "$art"
  for kind in attractor harmonograph julia sacks rose; do
    [ -e "$art/$kind-7.png" ] || run python3 "$DOT/src/art/mathart.py" "$kind" "$art/$kind-7.png" --seed 7
  done
}

tools() {
  local line name ver url sum files f tmp
  run mkdir -p "$HOME/.local/bin"
  for line in "${TOOLS[@]}"; do
    read -r name ver url sum files <<< "$line"
    if "$HOME/.local/bin/$name" --version 2>/dev/null | grep -qF "$ver"; then continue; fi
    tmp=$(mktemp -d)
    fetch "$url" "$sum" "$tmp/dl"
    if [ -z "$files" ]; then
      run install -m755 "$tmp/dl" "$HOME/.local/bin/$name"
    else
      case $url in
        *.zip) run unzip -qo "$tmp/dl" -d "$tmp" ;;
        *)     run tar -xzf "$tmp/dl" -C "$tmp" ;;
      esac
      for f in $files; do run install -m755 "$tmp/$f" "$HOME/.local/bin/${f##*/}"; done
    fi
    run rm -rf "$tmp"
  done
  if ! printf '%s  %s\n' "$LIMUSIC_SHA256" "$HOME/.local/bin/limusic.AppImage" | sha256sum -c --quiet - >/dev/null 2>&1; then
    fetch "$LIMUSIC_URL" "$LIMUSIC_SHA256" "$HOME/.local/bin/limusic.AppImage.new"
    run chmod +x "$HOME/.local/bin/limusic.AppImage.new"
    run mv "$HOME/.local/bin/limusic.AppImage.new" "$HOME/.local/bin/limusic.AppImage"
  fi
  [ -s "$HOME/.atuin/data/history.db" ] || run "$HOME/.local/bin/atuin" import bash
}

theme() { run "$HOME/.local/bin/rice" apply; }

user() {
  run gsettings set org.gnome.desktop.interface monospace-font-name 'JetBrainsMono Nerd Font 10'
  # File index refresh (every 20 min); the unit files come from the systemd stow package
  run systemctl --user daemon-reload
  run systemctl --user enable --now evry-index.timer
  run systemctl --user enable --now updates-notice.timer
  # Power profile: performance on the charger, balanced on battery, saver under 20 %; yours wins
  run systemctl --user enable --now power.service
  # File-manager helpers for iPhones (afc), cameras (gphoto2) and online accounts (goa): about
  # 60 MB idle, for nothing here. Phones over MTP and USB disks still mount.
  # Undo: systemctl --user unmask gvfs-afc-volume-monitor gvfs-gphoto2-volume-monitor gvfs-goa-volume-monitor
  run systemctl --user mask --now gvfs-afc-volume-monitor.service gvfs-gphoto2-volume-monitor.service gvfs-goa-volume-monitor.service
  # Default apps: PDFs in zathura, pictures in Loupe, text in Neovim inside Ghostty, archives in Engrampa
  run xdg-mime default org.pwmt.zathura.desktop application/pdf image/vnd.djvu application/x-cbz application/x-cbr application/vnd.comicbook+zip
  run xdg-mime default engrampa.desktop application/zip application/x-tar application/x-compressed-tar application/x-xz-compressed-tar \
    application/x-bzip-compressed-tar application/x-zstd-compressed-tar application/x-7z-compressed application/vnd.rar application/gzip application/zstd
  if [ -f /usr/share/applications/libreoffice-writer.desktop ]; then
    run xdg-mime default libreoffice-writer.desktop application/msword application/rtf application/vnd.oasis.opendocument.text application/vnd.openxmlformats-officedocument.wordprocessingml.document
    run xdg-mime default libreoffice-calc.desktop text/csv application/vnd.ms-excel application/vnd.oasis.opendocument.spreadsheet application/vnd.openxmlformats-officedocument.spreadsheetml.sheet
    run xdg-mime default libreoffice-impress.desktop application/vnd.ms-powerpoint application/vnd.oasis.opendocument.presentation application/vnd.openxmlformats-officedocument.presentationml.presentation
  fi
  run xdg-mime default org.gnome.Loupe.desktop image/png image/jpeg image/gif image/webp image/bmp image/tiff image/avif image/heic image/svg+xml image/x-portable-pixmap
  run xdg-mime default thunar.desktop inode/directory
  if command -v xfconf-query >/dev/null; then
    run xfconf-query -c thunar-volman -p /automount-drives/enabled -n -t bool -s true
    run xfconf-query -c thunar-volman -p /automount-media/enabled -n -t bool -s true
    run xfconf-query -c thunar -p /last-show-hidden -n -t bool -s false
    run xfconf-query -c thunar -p /last-menubar-visible -n -t bool -s false
  fi
  run xdg-mime default thorium-browser.desktop text/html x-scheme-handler/http x-scheme-handler/https
  [ -f "$HOME/.local/share/applications/lekha.desktop" ] && run xdg-mime default lekha.desktop application/epub+zip application/x-xopp
  [ -f "$HOME/.local/share/applications/lekha-link.desktop" ] && run xdg-mime default lekha-link.desktop x-scheme-handler/lekha
  run xdg-mime default nvim-ghostty.desktop text/plain text/markdown text/x-python text/x-csrc text/x-chdr text/x-c++src text/x-c++hdr \
    text/x-rust text/x-lua text/x-tex text/x-makefile text/x-shellscript application/x-shellscript application/json application/toml \
    application/x-yaml text/css text/x-log
  # Thorium flags hold absolute extension paths
  run mkdir -p ~/.config/thorium
  if [ "$DRY" = 0 ]; then
    sed "s|@HOME@|$HOME|g" "$DOT/src/thorium/thorium-flags.conf.in" > ~/.config/thorium/thorium-flags.conf
  fi
  # btop: the generated palette, on the terminal's own background
  if [ -f ~/.config/btop/btop.conf ]; then
    run sed -i 's/^color_theme = .*/color_theme = "rice"/; s/^theme_background = .*/theme_background = false/' ~/.config/btop/btop.conf
  fi
}

system() {
  run sudo apt-get install -y --no-install-recommends sddm \
    qml6-module-qtquick qml6-module-qtquick-window qml6-module-qtquick-controls \
    qml6-module-qtquick-layouts qml6-module-qtmultimedia \
    qml6-module-qt5compat-graphicaleffects qml6-module-qt-labs-folderlistmodel
  run sudo install -d /usr/share/sddm/themes /etc/sddm.conf.d
  run sudo rm -rf /usr/share/sddm/themes/dog-samurai
  run sudo cp -r "$DOT/system/sddm/dog-samurai" /usr/share/sddm/themes/dog-samurai
  run sudo install -m644 "$DOT/system/sddm/sddm.conf.d/theme.conf" /etc/sddm.conf.d/theme.conf
  echo "Switch display manager: sudo dpkg-reconfigure sddm   (rollback: lightdm)"
  run sudo apt-get install -y keyd
  run sudo install -Dm644 "$DOT/system/keyd/default.conf" /etc/keyd/default.conf
  # keyd types through a virtual keyboard: mark it built in, or disable-while-typing never fires
  run sudo install -Dm644 "$DOT/system/keyd/local-overrides.quirks" /etc/libinput/local-overrides.quirks
  run sudo systemctl enable keyd
  run sudo systemctl restart keyd
}

# zswap in front of a 16 GB swap file, swap tuning, thrashing protection, and 512 MB of memory kept
# for the desktop (niri, loka) under pressure, from memory/. zswap replaces zram: it keeps hot
# swapped pages compressed in RAM and writes cold ones to disk, where zram kept them in RAM forever.
# Undo: sudo rm /etc/tmpfiles.d/rice-zswap.conf /etc/sysctl.d/99-rice-memory.conf
#       /etc/tmpfiles.d/rice-mglru.conf /etc/systemd/system/user{,-}.slice.d/50-rice-session.conf;
#       sudo swapoff /swap.img, then reboot.
memory() {
  local swap=/swap.img want=$((16 * 1024 * 1024 * 1024)) used avail
  run sudo install -Dm644 "$DOT/system/memory/zswap.conf" /etc/tmpfiles.d/rice-zswap.conf
  run sudo install -Dm644 "$DOT/system/memory/99-rice-memory.conf" /etc/sysctl.d/99-rice-memory.conf
  run sudo install -Dm644 "$DOT/system/memory/mglru.conf" /etc/tmpfiles.d/rice-mglru.conf
  run sudo install -Dm644 "$DOT/system/memory/user-protect.conf" /etc/systemd/system/user.slice.d/50-rice-session.conf
  run sudo install -Dm644 "$DOT/system/memory/user-protect.conf" /etc/systemd/system/user-.slice.d/50-rice-session.conf
  run sudo systemd-tmpfiles --create /etc/tmpfiles.d/rice-zswap.conf /etc/tmpfiles.d/rice-mglru.conf
  run sudo sysctl -p /etc/sysctl.d/99-rice-memory.conf
  used=$(awk '/^SwapTotal/ {t=$2} /^SwapFree/ {f=$2} END {print t - f}' /proc/meminfo)
  avail=$(awk '/^MemAvailable/ {print $2}' /proc/meminfo)
  if [ $((used + 1048576)) -gt "$avail" ]; then
    echo "memory: $((used / 1024)) MB swapped out, $((avail / 1024)) MB free: close some apps, then run again"
    return 1
  fi
  if systemctl is-active -q systemd-zram-setup@zram0.service; then run sudo systemctl stop systemd-zram-setup@zram0.service; fi
  run sudo rm -f /etc/systemd/zram-generator.conf
  if dpkg -s systemd-zram-generator >/dev/null 2>&1; then run sudo apt-get purge -y systemd-zram-generator; fi
  if [ "$(stat -c %s "$swap" 2>/dev/null || echo 0)" -lt "$want" ]; then
    if swapon --show=NAME --noheadings | grep -qx "$swap"; then run sudo swapoff "$swap"; fi
    run sudo fallocate -l "$want" "$swap"
    run sudo chmod 600 "$swap"
    run sudo mkswap "$swap"
    run sudo swapon "$swap"
  fi
  grep -qE "^${swap}[[:space:]]" /etc/fstab || run sudo sh -c "printf '%s\tnone\tswap\tsw\t0\t0\n' $swap >> /etc/fstab"
  run sudo systemctl daemon-reload
  [ "$DRY" = 1 ] || { swapon --show; grep -H . /sys/module/zswap/parameters/{enabled,compressor,shrinker_enabled}; cat /sys/fs/cgroup/user.slice/memory.low; }
}

# niri, the desktop: pick "Niri" at login. Sources are fetched at the pinned commits, built as
# you (cargo), and only the finished files are installed with sudo.
# Undo: sudo rm /usr/local/bin/{niri,niri-session,xwayland-satellite} /etc/systemd/user/niri{.service,-shutdown.target}
#       /usr/local/share/wayland-sessions/niri.desktop /usr/local/share/xdg-desktop-portal/niri-portals.conf
#       /etc/nvidia/nvidia-application-profiles-rc.d/50-niri.json; stow -D -d ~/dotfiles/home -t ~ niri;
#       systemctl --user unmask localsearch-3.service (and the other localsearch units); rm ~/.config/autostart/localsearch*
wayland() {
  local src="${XDG_CACHE_HOME:-$HOME/.cache}/rice/src" name url commit f cfg="$HOME/.config/niri/config.kdl"
  local backup; backup="$BACKUP/$(date +%F)"
  run sudo apt-get update
  # no recommends: xdg-desktop-portal-gnome recommends gnome-shell, which brings gdm3 (a second
  # login manager) and mutter. Without them it still brings nautilus, its file-chooser backend.
  run sudo apt-get install -y --no-install-recommends "${WL_PKGS[@]}"
  # nautilus brings the localsearch file indexer, which would crawl the home folder on battery;
  # evry already indexes files, so it is kept off (for your account only)
  for f in /usr/lib/systemd/user/localsearch*.service; do
    if [ -e "$f" ]; then run systemctl --user mask "$(basename "$f")"; fi
  done
  for f in /etc/xdg/autostart/localsearch*.desktop; do
    if [ -e "$f" ]; then
      run mkdir -p "$HOME/.config/autostart"
      if [ "$DRY" != 1 ]; then printf '[Desktop Entry]\nHidden=true\n' > "$HOME/.config/autostart/$(basename "$f")"; fi
    fi
  done
  run mkdir -p "$src"
  for name in niri xwayland-satellite; do
    case $name in
      niri) url=https://github.com/niri-wm/niri.git commit=$NIRI_COMMIT ;;
      *) url=https://github.com/Supreeeme/xwayland-satellite.git commit=$XWS_COMMIT ;;
    esac
    [ -d "$src/$name/.git" ] || git_at "$url" "$commit" "$src/$name"
    if [ "$DRY" != 1 ] && [ "$(git -C "$src/$name" rev-parse HEAD)" != "$commit" ]; then
      echo "$src/$name is not at the pinned commit $commit; remove it and run again"; return 1
    fi
    run nice cargo build --release --locked --manifest-path "$src/$name/Cargo.toml"
  done
  run sudo install -Dm755 -s "$src/niri/target/release/niri" -t /usr/local/bin
  run sudo install -Dm755 "$src/niri/resources/niri-session" -t /usr/local/bin
  run sudo install -Dm755 -s "$src/xwayland-satellite/target/release/xwayland-satellite" -t /usr/local/bin
  run sudo install -Dm644 "$src/niri/resources/niri.service" "$src/niri/resources/niri-shutdown.target" -t /etc/systemd/user
  # the login screen lists Wayland sessions from /usr/local/share/wayland-sessions only (sddm theme.conf)
  run sudo install -Dm644 "$src/niri/resources/niri.desktop" /usr/local/share/wayland-sessions/niri.desktop
  run sudo sed -i 's|^Exec=niri-session$|Exec=/usr/local/bin/niri-session|' /usr/local/share/wayland-sessions/niri.desktop
  run sudo install -Dm644 "$DOT/system/sddm/sddm.conf.d/theme.conf" /etc/sddm.conf.d/theme.conf
  # an earlier version of this step put it in /usr/share (no package owns it there)
  if [ -e /usr/share/wayland-sessions/niri.desktop ] && ! dpkg -S /usr/share/wayland-sessions/niri.desktop >/dev/null 2>&1; then
    run sudo rm /usr/share/wayland-sessions/niri.desktop
  fi
  run sudo install -Dm644 "$DOT/system/wayland/niri-portals.conf" /usr/local/share/xdg-desktop-portal/niri-portals.conf
  run sudo install -Dm644 "$DOT/system/wayland/nvidia-niri.json" /etc/nvidia/nvidia-application-profiles-rc.d/50-niri.json
  # the niri config: linked like every other package (a config niri wrote itself is backed up)
  if [ -e "$cfg" ] && [ ! -L "$cfg" ]; then
    run mkdir -p "$backup/.config/niri"
    run mv "$cfg" "$backup/.config/niri/config.kdl"
  fi
  run stow --no-folding -d "$DOT/home" -t "$HOME" -R niri
  run systemctl --user daemon-reload                    # the niri unit without X11 autostart
  [ "$DRY" = 1 ] || { niri --version; niri validate -c "$cfg"; }
}

[ "${1:-}" = "--dry-run" ] && { DRY=1; shift; }
[ $# -eq 0 ] && { sed -n '2,15p' "$0"; exit 1; }
# Measured 2026-12-11: every boot waited 5.7 s for the network only because cups-browsed (looking
# for network printers; none are set up) wants network-online.target; ModemManager ran with no modem.
# Undo: sudo systemctl enable --now cups-browsed ModemManager NetworkManager-wait-online
#       apport-autoreport.path apport-autoreport.timer whoopsie.path; sudo rm /etc/sysctl.d/99-rice-power.conf
tune() {
  run sudo systemctl disable --now cups-browsed.service    # printing still works; add printers by hand
  run sudo systemctl disable NetworkManager-wait-online.service
  if ! mmcli -L 2>/dev/null | grep -q /Modem/; then run sudo systemctl disable --now ModemManager.service; fi
  run sudo install -Dm644 "$DOT/system/memory/99-rice-power.conf" /etc/sysctl.d/99-rice-power.conf
  run sudo sysctl -p /etc/sysctl.d/99-rice-power.conf
  # crash reports stay on this machine (/var/crash) instead of being uploaded automatically
  run sudo systemctl disable --now apport-autoreport.path apport-autoreport.timer whoopsie.path
}

# Network, measured 2026-12-12: the only ethernet profile shared this laptop's internet OUT over
# the cable (ipv4.method shared), so a cable into a wall socket gave no internet and the laptop
# answered other machines' address requests there. And no hotspot could run beside Wi-Fi.
#   1. "Wired": an ordinary DHCP profile, behind Wi-Fi for the internet; a profile that shares (a cable straight to
#      a Raspberry Pi) only comes up when nothing on the cable hands out an address (12 s).
#   2. ap0, a second interface on the Wi-Fi card, for the Personal Hotspot (hotspot, loka).
#   3. Tailscale: this user as its operator, so loka's switch can turn it on and off.
# Undo: nmcli connection delete Wired; sudo rm /etc/udev/rules.d/70-wifi-ap.rules
#       /etc/NetworkManager/conf.d/80-hotspot-ap0.conf; sudo iw dev ap0 del; sudo tailscale set --operator=
network() {
  local wl eth
  wl=$(nmcli -t -f DEVICE,TYPE device | awk -F: '$2=="wifi" && $1!="ap0" {print $1; exit}')
  eth=$(nmcli -t -f DEVICE,TYPE device | awk -F: '$2=="ethernet" {print $1; exit}')
  if [ -n "$eth" ] && ! nmcli -t -f NAME connection show | grep -qx Wired; then
    run nmcli connection add type ethernet ifname "$eth" con-name Wired \
      connection.autoconnect yes connection.autoconnect-priority 20 connection.autoconnect-retries 1 \
      ipv4.method auto ipv4.dhcp-timeout 12 ipv4.may-fail no ipv6.method auto ipv6.may-fail yes \
      ipv4.route-metric 700 ipv6.route-metric 700
  fi
  # Wi-Fi before the cable (Wi-Fi's routes are 600): measured 2026-12-12, the campus wall socket
  # hands out an address (10.40.x) but passes no IPv4 internet, and NetworkManager's check still
  # called it full, so a cable in front took IPv4 away. Without Wi-Fi the cable is still used.
  if nmcli -t -f NAME connection show | grep -qx Wired; then
    run nmcli connection modify Wired ipv4.route-metric 700 ipv6.route-metric 700
  fi
  if [ -n "$wl" ]; then
    run sudo install -Dm644 "$DOT/system/network/70-wifi-ap.rules" /etc/udev/rules.d/70-wifi-ap.rules
    run sudo install -Dm644 "$DOT/system/network/80-hotspot-ap0.conf" /etc/NetworkManager/conf.d/80-hotspot-ap0.conf
    run sudo nmcli general reload conf
    [ -e /sys/class/net/ap0 ] || run sudo iw dev "$wl" interface add ap0 type __ap
  fi
  if command -v tailscale >/dev/null; then run sudo tailscale set --operator="$USER"; fi
  # the cable: use it now if it gives internet (the sharing profile steps aside)
  if [ -n "$eth" ] && [ "$DRY" != 1 ]; then nmcli --wait 20 connection up Wired >/dev/null 2>&1 || echo "Wired: no address on the cable; the sharing profile stays"; fi
  [ "$DRY" = 1 ] || "$HOME/.local/bin/hotspot" status
}

for step in "$@"; do
  case "$step" in
    packages|link|build|tools|extras|theme|user|system|memory|wayland|tune|network) "$step" ;;
    all) packages; wayland; link; build; tools; extras; theme; user; system; memory ;;
    *) echo "unknown step: $step"; exit 1 ;;
  esac
done
