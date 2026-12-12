#!/bin/bash
# Idempotent setup. Usage: ./install.sh [--dry-run] <step...>
#   packages  apt + uv packages for the i3 desktop      (sudo)
#   link      back up clashing files, then stow every package into ~
#   build     compile evry (file search + rofi tabs), mochi (desktop cat), mathwall (live wallpaper), limusic (rice.so), loka, hop; Neovim plugins
#   extras    Pokémon terminal sprites, a first set of mathematical wallpapers
#   theme     generate colours from the current wallpaper
#   user      default apps, the evry index timer, lock hooks, XFCE keybinding (no sudo)
#   system    SDDM + Dog Samurai theme, keyd (Caps Lock and the Right Alt layer)   (sudo)
#   memory    zram swap, swap tuning, thrashing protection: no more frozen desktop   (sudo)
#   wayland   niri (Wayland) as a second session at login, built from pinned sources  (sudo)
#   tune      boot 5 s faster, fewer idle wakeups, no crash reports sent to Ubuntu   (sudo)
#   network   internet from the cable first, Personal Hotspot beside Wi-Fi, Tailscale on/off from loka  (sudo)
#   all       packages link build extras theme user system memory
set -euo pipefail
DOT="$(cd "$(dirname "$0")" && pwd)"
LOCK="$DOT/lockscreen/lock.sh"
STOW_PKGS=(i3 niri rofi picom ghostty bash gtk systemd zathura fastfetch rice apps nvim fontconfig tmux flow)
APT_PKGS=(i3 rofi picom starship stow fonts-inter feh
          policykit-1-gnome brightnessctl playerctl maim slop xdotool ffmpeg obs-studio xclip xfce4-clipman network-manager-gnome
          btop tty-clock ncal fastfetch cava gawk
          i3lock xss-lock imagemagick libnotify-bin x11-xserver-utils xinput
          pipewire-pulse wireplumber pavucontrol blueman arandr
          papirus-icon-theme gnome-themes-extra xsettingsd
          exo-utils xfce4-settings xfce4-power-manager zenity numlockx
          zathura zathura-pdf-poppler zathura-djvu zathura-cb poppler-utils
          fzf bat eza zoxide chafa qalc jq golang-go
          rofi-dev libglib2.0-dev libcairo2-dev libx11-dev libxext-dev libgl-dev build-essential lazygit
          python3-numpy python3-pil python3-cairo python3-venv
          fonts-dejavu-core fonts-noto-cjk fonts-noto-color-emoji)
# Not in apt: JetBrainsMono Nerd Font (bar and menu icons), OpenMono + OpenMono Nerd (~/.local/share/fonts/openmono, github.com/anomalyco/openmono), Paper Mono (~/.local/share/fonts/papermono, github.com/paper-design/paper-mono), ghostty, thorium, limusic AppImage, cargo (rustup.rs, for evry and loka),
# typst (~/.local/bin), catppuccin-mocha-peach-cursors (~/.icons)
DRY=0
# Every download is pinned: a file by its SHA-256, a git repository by commit, a tool by version.
# To update one, change the version and its hash or commit together.
NVIM_VERSION=0.12.7
NVIM_SHA256=bb488a65a18b75c4bf35f128ac91b962eab845ba0e89685f33609b70f6090a12
BLESH_COMMIT=152942758f567e51fd17bdc7b3783d27b3c476aa    # 0.4.0-devel4, sourced by every bash
SPRITES_COMMIT=5802ff67520be2ff6117a0abc78a08501f6252ad  # printed straight to the terminal
NIRI_COMMIT=8ed0da44d974c32c6877d2f4630c314da0717ecb      # niri v26.04
XWS_COMMIT=b83eab900644e4c7c77982ce3d44cb490f0c5e1d       # xwayland-satellite v0.8.3 (X11 apps on niri)
# niri's build needs, then what a Wayland session uses in place of the X11 tools
WL_PKGS=(libseat-dev libdisplay-info-dev libdbus-1-dev libwayland-dev wayland-protocols libgbm-dev libinput-dev
         libxkbcommon-dev libudev-dev libpango1.0-dev libpipewire-0.3-dev libegl-dev libxcb-cursor-dev clang pkg-config
         xwayland xdg-desktop-portal-gnome xdg-desktop-portal-gtk gnome-keyring
         wl-clipboard grim slurp wtype swaylock swayidle swaybg wlsunset mako-notifier wf-recorder)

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
  command -v wal >/dev/null || run uv tool install 'pywal16==3.8.15'
}

link() {
  local backup pkg f rel target
  backup="$DOT/.backup/$(date +%F)"
  for pkg in "${STOW_PKGS[@]}"; do
    while IFS= read -r f; do
      rel="${f#"$DOT/$pkg/"}"; target="$HOME/$rel"
      if [ -e "$target" ] && [ ! -L "$target" ]; then
        echo "backup: $target"
        run mkdir -p "$backup/$(dirname "$rel")"
        run mv "$target" "$backup/$rel"
      fi
    done < <(find "$DOT/$pkg" -type f)
  done
  run stow --no-folding -d "$DOT" -t "$HOME" -R "${STOW_PKGS[@]}"
  # loka helpers are plain scripts, linked one by one
  run mkdir -p "$HOME/.local/bin"
  for f in "$DOT"/loka/bin/*; do run ln -sfn "$f" "$HOME/.local/bin/$(basename "$f")"; done
  run git -C "$DOT" config core.hooksPath .githooks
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
  run env RUSTFLAGS="${RUSTFLAGS:--C target-cpu=native}" make -C "$DOT/evry" install      # ~/.local/bin/evry, ~/.local/lib/rofi/{files,calc}.so
  run make -C "$DOT/mochi" install     # ~/.local/bin/mochi
  run make -C "$DOT/mathwall" install  # ~/.local/bin/mathwall (live wallpaper)
  run make -C "$DOT/limusic" install   # ~/.local/lib/limusic-rice/rice.so (limusic in the desktop colours)
  run "$HOME/.local/bin/evry" index
  # Go checks each module against sum.golang.org, so a pinned version is a pinned build
  command -v sesh >/dev/null || run env GOBIN="$HOME/.local/bin" go install github.com/joshmedeski/sesh/v2@v2.35.0
  command -v flow >/dev/null || run env GOBIN="$HOME/.local/bin" go install github.com/programmersd21/flow/cmd/flow@v0.4.2
  command -v gitleaks >/dev/null || run env GOBIN="$HOME/.local/bin" go install github.com/zricethezav/gitleaks/v8@v8.30.1
  command -v shellcheck >/dev/null || run uv tool install 'shellcheck-py==0.11.0.1'
  run env RUSTFLAGS="${RUSTFLAGS:--C target-cpu=native}" cargo build --release --manifest-path "$DOT/loka/shell/Cargo.toml"
  run install -m755 "$DOT/loka/shell/target/release/loka" "$HOME/.local/bin/loka"
  run env RUSTFLAGS="${RUSTFLAGS:--C target-cpu=native}" cargo build --release --manifest-path "$DOT/hop/Cargo.toml"
  run install -m755 "$DOT/hop/target/release/hop" "$HOME/.local/bin/hop"
  # Neovim: Python language server and debugger through uv; the rest installs itself on first start
  command -v basedpyright-langserver >/dev/null || run uv tool install 'basedpyright==1.40.2'
  [ -x "$HOME/.local/share/nvim/debugpy/bin/python" ] || {
    run uv venv "$HOME/.local/share/nvim/debugpy"
    run uv pip install --python "$HOME/.local/share/nvim/debugpy/bin/python" 'debugpy==1.8.22'
  }
  run nvim --headless "+Lazy! restore" +qa
}

extras() {
  local sprites="$HOME/.local/share/pokemon-colorscripts" art="$HOME/Pictures/wallpapers/mathart" kind
  [ -d "$sprites" ] || git_at https://gitlab.com/phoneybadger/pokemon-colorscripts.git "$SPRITES_COMMIT" "$sprites"
  if [ ! -f "$HOME/.local/share/blesh/ble.sh" ]; then
    local blesh; blesh="$(mktemp -d)"
    run rmdir "$blesh"
    git_at https://github.com/akinomyoga/ble.sh.git "$BLESH_COMMIT" "$blesh"
    run make -C "$blesh" install PREFIX="$HOME/.local"
    run rm -rf "$blesh"
  fi
  run mkdir -p "$art"
  for kind in attractor harmonograph julia sacks rose; do
    [ -e "$art/$kind-7.png" ] || run python3 "$DOT/art/mathart.py" "$kind" "$art/$kind-7.png" --seed 7
  done
}

theme() { run "$HOME/.local/bin/rice" apply; }

user() {
  # One lock for everything: xflock4 (Ctrl+Alt+L, session menu) -> lock.sh
  run xfconf-query -c xfce4-session -p /general/LockCommand -n -t string -s "$LOCK"
  run xfconf-query -c xfce4-keyboard-shortcuts -p "/commands/custom/<Super>g" -n -t string -s "$LOCK"
  # Lock before suspend / on loginctl lock-session (XFCE session; i3 starts its own)
  run mkdir -p ~/.config/autostart
  if [ "$DRY" = 0 ]; then
    printf '[Desktop Entry]\nType=Application\nName=xss-lock\nExec=xss-lock --transfer-sleep-lock -- %s\n' "$LOCK" > ~/.config/autostart/xss-lock.desktop
  fi
  run xfconf-query -c xfce4-screensaver -p /lock/enabled -n -t bool -s false
  run gsettings set org.gnome.desktop.interface monospace-font-name 'JetBrainsMono Nerd Font 10'
  # File index refresh (every 20 min); the unit files come from the systemd stow package
  run systemctl --user daemon-reload
  run systemctl --user enable --now evry-index.timer
  # Power profile: performance on the charger, balanced on battery, saver under 20 %; yours wins
  run systemctl --user enable --now power.service
  # Default apps: PDFs in zathura, text in Neovim inside Ghostty
  run xdg-mime default org.pwmt.zathura.desktop application/pdf image/vnd.djvu application/x-cbz application/x-cbr application/vnd.comicbook+zip
  run xdg-mime default nvim-ghostty.desktop text/plain text/markdown text/x-python text/x-csrc text/x-chdr text/x-c++src text/x-c++hdr \
    text/x-rust text/x-lua text/x-tex text/x-makefile text/x-shellscript application/x-shellscript application/json application/toml \
    application/x-yaml text/css text/x-log
  # Thorium flags hold absolute extension paths
  run mkdir -p ~/.config/thorium
  if [ "$DRY" = 0 ]; then
    sed "s|@HOME@|$HOME|g" "$DOT/thorium/thorium-flags.conf.in" > ~/.config/thorium/thorium-flags.conf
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
  run sudo cp -r "$DOT/sddm/dog-samurai" /usr/share/sddm/themes/dog-samurai
  run sudo install -m644 "$DOT/sddm/sddm.conf.d/theme.conf" /etc/sddm.conf.d/theme.conf
  echo "Switch display manager: sudo dpkg-reconfigure sddm   (rollback: lightdm)"
  run sudo apt-get install -y keyd
  run sudo install -Dm644 "$DOT/keyd/default.conf" /etc/keyd/default.conf
  # keyd types through a virtual keyboard: mark it built in, or disable-while-typing never fires
  run sudo install -Dm644 "$DOT/keyd/local-overrides.quirks" /etc/libinput/local-overrides.quirks
  run sudo systemctl enable keyd
  run sudo systemctl restart keyd
}

# Compressed swap in RAM and thrashing protection, from memory/ (each file says what it does).
# Undo: sudo rm /etc/systemd/zram-generator.conf /etc/sysctl.d/99-rice-memory.conf
#       /etc/tmpfiles.d/rice-mglru.conf, then reboot.
memory() {
  run sudo apt-get install -y systemd-zram-generator
  run sudo install -Dm644 "$DOT/memory/zram-generator.conf" /etc/systemd/zram-generator.conf
  run sudo install -Dm644 "$DOT/memory/99-rice-memory.conf" /etc/sysctl.d/99-rice-memory.conf
  run sudo install -Dm644 "$DOT/memory/mglru.conf" /etc/tmpfiles.d/rice-mglru.conf
  run sudo systemctl daemon-reload
  run sudo systemctl restart systemd-zram-setup@zram0.service
  run sudo sysctl -p /etc/sysctl.d/99-rice-memory.conf
  run sudo systemd-tmpfiles --create /etc/tmpfiles.d/rice-mglru.conf
  [ "$DRY" = 1 ] || swapon --show
}

# niri as a second session: pick "Niri" at login; i3 stays as it is. Sources are fetched at the
# pinned commits, built as you (cargo), and only the finished files are installed with sudo.
# Undo: sudo rm /usr/local/bin/{niri,niri-session,xwayland-satellite} /etc/systemd/user/niri{.service,-shutdown.target}
#       /usr/local/share/wayland-sessions/niri.desktop /usr/local/share/xdg-desktop-portal/niri-portals.conf
#       /etc/nvidia/nvidia-application-profiles-rc.d/50-niri.json; stow -D -d ~/dotfiles -t ~ niri;
#       systemctl --user unmask localsearch-3.service (and the other localsearch units); rm ~/.config/autostart/localsearch*
wayland() {
  local src="${XDG_CACHE_HOME:-$HOME/.cache}/rice/src" name url commit f cfg="$HOME/.config/niri/config.kdl"
  local backup; backup="$DOT/.backup/$(date +%F)"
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
  run sudo install -Dm644 "$DOT/sddm/sddm.conf.d/theme.conf" /etc/sddm.conf.d/theme.conf
  # an earlier version of this step put it in /usr/share (no package owns it there)
  if [ -e /usr/share/wayland-sessions/niri.desktop ] && ! dpkg -S /usr/share/wayland-sessions/niri.desktop >/dev/null 2>&1; then
    run sudo rm /usr/share/wayland-sessions/niri.desktop
  fi
  run sudo install -Dm644 "$DOT/wayland/niri-portals.conf" /usr/local/share/xdg-desktop-portal/niri-portals.conf
  run sudo install -Dm644 "$DOT/wayland/nvidia-niri.json" /etc/nvidia/nvidia-application-profiles-rc.d/50-niri.json
  # the niri config: linked like every other package (a config niri wrote itself is backed up)
  if [ -e "$cfg" ] && [ ! -L "$cfg" ]; then
    run mkdir -p "$backup/.config/niri"
    run mv "$cfg" "$backup/.config/niri/config.kdl"
  fi
  run stow --no-folding -d "$DOT" -t "$HOME" -R niri
  run systemctl --user daemon-reload                    # the niri unit without X11 autostart
  [ "$DRY" = 1 ] || { niri --version; niri validate -c "$cfg"; }
}

[ "${1:-}" = "--dry-run" ] && { DRY=1; shift; }
[ $# -eq 0 ] && { sed -n '2,14p' "$0"; exit 1; }
# Measured 2026-12-11: every boot waited 5.7 s for the network only because cups-browsed (looking
# for network printers; none are set up) wants network-online.target; ModemManager ran with no modem.
# Undo: sudo systemctl enable --now cups-browsed ModemManager NetworkManager-wait-online
#       apport-autoreport.path apport-autoreport.timer whoopsie.path; sudo rm /etc/sysctl.d/99-rice-power.conf
tune() {
  run sudo systemctl disable --now cups-browsed.service    # printing still works; add printers by hand
  run sudo systemctl disable NetworkManager-wait-online.service
  if ! mmcli -L 2>/dev/null | grep -q /Modem/; then run sudo systemctl disable --now ModemManager.service; fi
  run sudo install -Dm644 "$DOT/memory/99-rice-power.conf" /etc/sysctl.d/99-rice-power.conf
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
    run sudo install -Dm644 "$DOT/network/70-wifi-ap.rules" /etc/udev/rules.d/70-wifi-ap.rules
    run sudo install -Dm644 "$DOT/network/80-hotspot-ap0.conf" /etc/NetworkManager/conf.d/80-hotspot-ap0.conf
    run sudo nmcli general reload conf
    [ -e /sys/class/net/ap0 ] || run sudo iw dev "$wl" interface add ap0 type __ap
  fi
  if command -v tailscale >/dev/null; then run sudo tailscale set --operator="$USER"; fi
  # the cable: use it now if it gives internet (the sharing profile steps aside)
  if [ -n "$eth" ] && [ "$DRY" != 1 ]; then nmcli --wait 20 connection up Wired >/dev/null 2>&1 || echo "Wired: no address on the cable; the sharing profile stays"; fi
  [ "$DRY" = 1 ] || hotspot status
}

for step in "$@"; do
  case "$step" in
    packages|link|build|extras|theme|user|system|memory|wayland|tune|network) "$step" ;;
    all) packages; link; build; extras; theme; user; system; memory ;;
    *) echo "unknown step: $step"; exit 1 ;;
  esac
done
