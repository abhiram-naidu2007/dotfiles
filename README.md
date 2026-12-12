<div align="center">

<img src="assets/wallpaper/signal/signal.png" alt="Signal world wallpaper" width="100%">

# dotfiles

**A Linux desktop that works like a Mac and looks like nothing else.**<br>
niri on Wayland, one Rust shell, a real Settings app, a sound for every meaning, four colour worlds, a 10 ms file search.

![Ubuntu 26.04](https://img.shields.io/badge/Ubuntu-26.04-E95420?style=flat-square&logo=ubuntu&logoColor=white)
![Wayland + niri](https://img.shields.io/badge/Wayland-niri-6E56CF?style=flat-square&logo=wayland&logoColor=white)
![Rust](https://img.shields.io/badge/shell-Rust-B7410E?style=flat-square&logo=rust&logoColor=white)
![Neovim](https://img.shields.io/badge/editor-Neovim-57A143?style=flat-square&logo=neovim&logoColor=white)
![RAM](https://img.shields.io/badge/shell%20RAM-~30%20MB-444?style=flat-square)

[Install](#install) · [Keys](#everyday-keys) · [Trackpad](#trackpad) · [loka](#loka--the-shell) · [Settings](#settings) · [Sounds](#sounds) · [Worlds](#worlds-and-moods) · [evry](#evry--file-search) · [Tools](#tools) · [Safety](#safety) · [Health](#health-and-tests) · [Layout](#repository-layout)

</div>

---

## Highlights

| | |
|---|---|
| **niri** | A scrolling tiling compositor: windows in columns, workspaces up and down, an overview, Alt+Tab with previews. A lone window fills the screen, a second one splits it in halves. |
| **loka** | One Rust binary is the bar, the dynamic island, the control centre, the notification daemon, the tray host and the clipboard history. About 30 MB, under 1 % CPU at idle. |
| **Settings** | A libadwaita app with 15 panes (Wi-Fi to About), in the style of GNOME Settings and macOS System Settings. It writes niri's config through `niri validate`, so a bad value never reaches the desktop. |
| **Like a Mac** | Natural scrolling, two-finger right click, three-finger swipes that follow the fingers, a hot corner, Quick Look, a Personal Hotspot. |
| **Sounds with meaning** | 16 sounds, one instrument, one key. Rising is yes, falling is no; what you did answers, what arrives calls. |
| **Worlds** | Signal, Velvet, Prism and Noir: each brings its own colours, type and motion to every program at once. A paper mood for reading. |
| **evry** | Every file on the disk, searched as you type: 865 000 entries indexed in 2.7 s, about 10 ms per query, no daemon. |
| **Safe by default** | Untrusted files open in a Landlock jail, passwords never reach a command line or the clipboard history, every download is pinned. |

## Install

```sh
git clone https://github.com/abhiram-naidu2007/dotfiles ~/dotfiles && cd ~/dotfiles
./install.sh --dry-run all                          # print what would happen, change nothing
./install.sh all                                    # packages, niri, links, builds, theme, login screen, memory
./install.sh tune network                           # faster boot; Wired behind Wi-Fi, hotspot, Tailscale
```

Log out and pick **Niri** at the login screen. Every step can run again safely. `link` moves any clashing file to `~/.local/state/dotfiles/backup/<date>/` first; `stow -D -d ~/dotfiles/home -t ~ <pkg>` undoes one package. Every download is pinned (Neovim by SHA-256, ble.sh, niri and the sprites by commit, Go and Python tools by version), and a mismatch stops the install.

<details>
<summary><b>What each step does</b></summary>

| Step | Does |
|---|---|
| `packages` | apt packages, pywal16 through uv (sudo) |
| `wayland` | builds niri and xwayland-satellite from pinned commits, installs the Wayland tools, adds "Niri" to the login screen (sudo) |
| `link` | backs up clashing files, stows every package in `home/` into `~` |
| `build` | evry, mathwall, limusic `rice.so`, loka, Neovim language servers and plugins. These are copies: after a source change run it again (`dots doctor` says when) |
| `extras` | Pokémon terminal sprites, a first set of mathematical wallpapers |
| `theme` | generates every colour file from the current world |
| `user` | default apps, the evry index timer, power profiles, Thorium flags |
| `system` | SDDM with the Dog Samurai theme; keyd and its touchpad quirk (sudo) |
| `memory` | compressed swap in RAM (zram), swap tuned for it, and the kernel's thrashing protection: under memory pressure the biggest job is stopped instead of the desktop freezing (sudo) |
| `tune` | turns off what slows the boot and wakes the CPU for nothing (a network wait with no printers, crash uploads) (sudo) |
| `network` | an ordinary DHCP profile for the cable, behind Wi-Fi; `ap0` beside Wi-Fi for the hotspot; Tailscale switchable from loka (sudo) |

Not in apt: JetBrainsMono Nerd Font, ghostty, Thorium, the limusic AppImage, cargo (rustup.rs), typst, the catppuccin cursor.

</details>

## Everyday keys

<kbd>Super</kbd> is the Windows key. <kbd>Super</kbd> <kbd>/</kbd> shows the keys; Settings › Keyboard Shortcuts searches every one; `cheat WORDS` does the same in a terminal.

| Key | Action |
|---|---|
| <kbd>Super</kbd> <kbd>Space</kbd> | Launcher: Apps. <kbd>Ctrl</kbd> <kbd>Tab</kbd> moves to Files, Web, Calc, Windows and Keys and keeps what you typed |
| <kbd>Super</kbd> <kbd>O</kbd> · <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>O</kbd> | Any file on the disk, as you type · PDFs, newest first |
| <kbd>Super</kbd> <kbd>U</kbd> · <kbd>Super</kbd> <kbd>=</kbd> | Web: bookmarks of every browser profile, or search · Calculator |
| <kbd>Super</kbd> <kbd>W</kbd> · <kbd>Alt</kbd> <kbd>Tab</kbd> | Any window by name · recent windows with previews |
| <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>↑</kbd> · <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>↓</kbd> | Overview · show the desktop |
| <kbd>Super</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd> <kbd>F</kbd> <kbd>G</kbd> | Workspaces 1 to 5 from the home row. <kbd>Super</kbd> <kbd>Tab</kbd> flips back |
| <kbd>Super</kbd> <kbd>X</kbd> · <kbd>N</kbd> · <kbd>Y</kbd> · <kbd>I</kbd> | Control centre · notifications · calendar · Settings |
| <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>D</kbd> · <kbd>Super</kbd> <kbd>Alt</kbd> <kbd>F</kbd> | Do not disturb · focus: 25 quiet minutes, a chime at the end |
| <kbd>Super</kbd> <kbd>C</kbd> · <kbd>Super</kbd> <kbd>.</kbd> | Clipboard history · emoji, symbols, kaomoji and snippets |
| <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>Enter</kbd> | Plumb: the selected text goes where it belongs (`file:42` to Neovim, a URL, a DOI, `5 km to mi`, `#ff8800`) |
| <kbd>PrtSc</kbd> · <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>S</kbd> · <kbd>Super</kbd> <kbd>PrtSc</kbd> | Whole screen · an area · capture menu. <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>R</kbd> records |
| <kbd>Super</kbd> <kbd>B</kbd> · <kbd>Z</kbd> · <kbd>M</kbd> · <kbd>E</kbd> | Thorium · WhatsApp · music · files: each goes to the open window first |
| <kbd>Super</kbd> <kbd>R</kbd> | Hints: letters on every link and button in the browser |
| <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>T</kbd> then a letter | Look: <kbd>T</kbd> worlds, <kbd>N</kbd> next world, <kbd>A</kbd> math art, <kbd>W</kbd> showcase, <kbd>K</kbd> kaomoji |
| <kbd>Super</kbd> <kbd>P</kbd> | Display layout: mirror, extend, monitor only, laptop only |
| <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>P</kbd> · <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>P</kbd> | Power profile · colour picker |
| <kbd>Super</kbd> <kbd>Esc</kbd> · <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>Esc</kbd> | Power menu · lock |

Caps Lock is Esc when tapped and Ctrl when held; Right Alt held turns `h j k l` into arrows in every program (keyd, below Wayland). Printed sheets in [`docs/`](#docs).

## Trackpad

| Gesture | Does |
|---|---|
| Two fingers | scroll, naturally (the content follows the fingers); a two-finger click is a right click, three fingers a middle click |
| Three fingers sideways | through the columns, tracking the fingers |
| Three fingers up / down | through the workspaces, one per swipe |
| Four fingers up / down | the overview |
| Top-left corner | the overview |

On lifting, the speed of the last 150 ms is projected to where the motion would stop, and a spring starts at the fingers' speed. Pointer speed, tap to click and scroll direction are in Settings › Trackpad.

## loka · the shell

`src/loka/shell/` builds one binary, `~/.local/bin/loka`. It draws with tiny-skia into Wayland layer surfaces, talks to niri, PipeWire, UPower, NetworkManager, BlueZ, logind, MPRIS and power-profiles-daemon directly, and owns `org.freedesktop.Notifications` and the StatusNotifier watcher. Night light goes through wlr-gamma-control: no extra program runs.

```
bar ──── workspaces · focused window · stats · tray · Wi-Fi · Bluetooth · volume · battery · power
island ─ clock · toasts · volume / brightness OSD · now playing · REC · focus countdown · hides over fullscreen
pages ── Wi-Fi · network (cable, hotspot with a join code, Tailscale) · Bluetooth · audio mixer
         battery history · recording · calendar · notifications · clipboard · settings · power
```

- Every page works from the keyboard: <kbd>Tab</kbd> and arrows move, <kbd>Enter</kbd> acts, <kbd>Esc</kbd> goes back.
- Commands: `loka-key NAME` or `loka msg NAME`, where NAME is one of `controls wifi bluetooth audio battery record recordToggle calendar notifications clipboard settings powermenu worlds worldNext dnd focus config close`.
- `loka.service` restarts it 1 s after a crash, and D-Bus starts it when a notification arrives while it is down. Logs: `journalctl --user -u loka`.
- A cable that gives an address but no internet is shown as such; behind a captive portal the login page is one click away.
- A new network's password goes to NetworkManager over D-Bus, never on a command line. The clipboard history leaves out password managers and copies over 24 MB, and its files are readable only by you.
- Build: `./install.sh build`, or `cargo build --release` in `src/loka/shell/` and copy `target/release/loka` to `~/.local/bin/`.
- Try it without touching the desktop: `make e2e` starts a nested niri on a hidden display; `dbus-run-session -- src/loka/dev/bus-test.sh` runs a fake NetworkManager and logind on a private bus.

## Settings

`loka-settings` (<kbd>Super</kbd> <kbd>I</kbd>) is a libadwaita app: Wi-Fi, Network, Bluetooth, Sound, Displays, Appearance, Notifications, Battery, Lock Screen, Keyboard, Trackpad, Keyboard Shortcuts, Date & Time, Storage and About. It searches every setting, opens on a pane (`loka-settings wifi`), and loka's pages link to it.

- Display changes ask to be kept and go back by themselves after 15 s.
- Keyboard, trackpad and display settings go to `~/.config/niri/{input,display}.kdl`, which niri includes and reloads live; each file is checked with `niri validate` first.
- Lock and screen-off times go to `~/.config/loka/idle.env`, read by `loka-idle` (swayidle).

## Sounds

One meaning per sound, one instrument, one key (D major pentatonic), so any two that overlap still agree. Rising means yes or on, falling means no or off.

| Kind | Sounds |
|---|---|
| **What arrives** (calls you) | `alert` the machine needs you now (battery at 5 % says it twice) · `notify` a message · `connect` / `disconnect` a device · `charge` |
| **What you did** (answers you) | `done` copied, saved · `denied` that failed · `on` / `off` mic, Do not Disturb, game mode, caffeine, night light, Wi-Fi, Bluetooth, focus · `recstart` / `recstop` · `screenshot` · `arm` press again to confirm · `open` / `close` · the volume scale `vol0`…`vol10` |
| **Reward** | `complete` the focus timer ran out |
| **Silent** | what you watch happen: workspaces, windows, gestures, the launcher, wallpapers |

Do not Disturb holds back what arrives; what you do still answers. Game mode silences everything but `alert`. The samples sit in PipeWire's cache, so a sound costs no process and no file read.

A script picks its sound with the freedesktop `sound-name` hint (`outcome-success`, `outcome-failure`, …) or turns it off with `suppress-sound`. The built-in set is synthesized by `src/loka/sounds/make.py`. Use your own with `rice-sound import EVENT FILE` or `rice-sound kit DIR`; they are kept in `~/.local/share/rice/sounds`, never committed. `rice-sound reset all` goes back.

## Worlds and moods

One palette drives everything. `src/theme/apply.py` turns the world's hues into an OKLCH palette with fixed lightness and contrast targets, then renders every file in `src/theme/templates/` into niri, ghostty, bash, Neovim, rofi, GTK, zathura, btop, cava, mako, Thorium and limusic.

| World | Character |
|---|---|
| **Signal** | graphite and one red signal: near-monochrome, mono type, quick and exact. The default |
| **Velvet** | deep indigo, gold and rose: lacquered pills, Telugu letterforms, a slow sway |
| **Prism** | the wallpaper's own colours (its hues only; lightness and contrast stay fixed). Drop any picture in and the whole desktop follows it |
| **Noir** | ink: pure black and white, sharp corners, one seal-red accent |

| Mood | Look |
|---|---|
| **night** | the world's own theme |
| **paper** | cream and ink for reading: a fixed palette and the wallpaper reprinted in ink |

`rice world NAME [FILE]` changes the world, `rice mode night|paper|next` the mood, `rice wall PATH|next|random` the picture, `rice scene NAME` a still of a math scene, `rice pick` all of them in one grid. Open windows change at once: loka, niri, ghostty, bash (at the next prompt), Neovim, zathura, GTK apps, cava and the browser's next new tab. Pictures go in `assets/wallpaper/WORLD/` or `~/Pictures/wallpapers`.

> [!IMPORTANT]
> Never edit generated files (`colors.*`, `starship.toml`, `gtk.css`, `nvim/colors/rice.lua` …). Edit `src/theme/templates/*` and run `rice`.

## evry · file search

`evry index` walks the disk (about 865 000 entries in 2.7 s) into one flat file. Each query memory-maps it and runs a SIMD substring scan over every name: about 10 ms, no daemon, nothing kept in RAM. A systemd timer refreshes the index every 20 minutes at idle priority. Details: [`src/evry/README.md`](src/evry/README.md).

| Query | Means |
|---|---|
| `thesis pdf` | all words match, at least one in the file name. A capital letter makes a word case-sensitive |
| `notes/` `docs/intro` | anything inside a folder named like that |
| `pdf: doc: img: vid: audio: code: zip: dir: file: home: sys: ext:rs *.png` | filters; without a plain word, newest first |

In the launcher: <kbd>Enter</kbd> open, <kbd>Shift</kbd> <kbd>Enter</kbd> show in folder, <kbd>Ctrl</kbd> <kbd>I</kbd> Quick Look, <kbd>Ctrl</kbd> <kbd>Y</kbd> copy path, <kbd>Ctrl</kbd> <kbd>T</kbd> terminal there, <kbd>Ctrl</kbd> <kbd>O</kbd> edit in Neovim. In a terminal: `evry WORDS`, or `ev` for a live search with preview.

## Tools

| Command | What it is |
|---|---|
| `desk` | the desktop's verbs: clipboard, typing, window title and size, raise or start an app, and the helpers in `~/.local/lib/desk` (`desk capture`, `desk lock`, `desk power`, `desk display`, …) |
| `glyph` | emoji (from Python's Unicode tables), symbols, kaomoji, snippets with `{date}` `{clipboard}` |
| `plumb` | the selected text goes where it belongs (after Plan 9's plumber). A script or `.desktop` file is shown, never run |
| `ql FILE` | Quick Look: pictures, PDF pages, video frames, audio waveform, code, folders |
| `hotspot on\|off\|status` | Personal Hotspot beside Wi-Fi, on `ap0` |
| `power` | power profiles by themselves: performance on mains, balanced on battery, saver at 20 %. `power run CMD` holds one for a job |
| `jail -- CMD` | a program with only the files you name, no network |
| `niri-fill` | a lone window fills the screen, a second one splits it in halves |

## Safety

- **Untrusted files run in a jail.** `jail -- CMD` gives a program only the files you name (`--read`, `--write`) and no network, display, D-Bus or sudo (Landlock and seccomp, no root). Quick Look runs ffmpeg, pdftoppm, ImageMagick and `file` in it.
- **Secrets stay out of sight.** Wi-Fi passwords go over D-Bus, never on a command line; the clipboard history skips password managers; `make check` runs gitleaks before every commit.
- **Nothing unpinned.** Every download is checked against a hash, a commit or a version.
- **Tests never touch the live desktop.** They run on their own hidden displays, runtime folders and D-Bus; a nested niri cannot move the real session's services.
- **Memory pressure stops the biggest job, not the desktop** (`install.sh memory`).

## Health and tests

```sh
dots doctor      # failing checks, dead services, recent errors, installed builds older than their source
make check       # every linter and the secret scan, also the pre-commit hook
make e2e         # presses real keys in a hidden Neovim and a hidden niri
deskbench 60     # CPU, memory and wakeups of the desktop itself, and whether the NVIDIA GPU slept
```

`dots undo <hash>` takes one commit back. Preview a palette without applying it: `src/theme/apply.py --check --world prism IMAGE`.

## Docs

| Sheet | For |
|---|---|
| [`docs/keyboard.md`](docs/keyboard.md) | Caps Lock and the Right Alt layer, tmux, speed habits |
| [`docs/nvim.md`](docs/nvim.md) | Neovim keys, trainers and a learning ladder |
| [`docs/git.md`](docs/git.md) · [`docs/bash.md`](docs/bash.md) | git and gh · bash |

Printable versions: `make -C docs/typst` writes PDFs to `docs/pdf/` (needs `typst`); <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>O</kbd> finds them.

## Repository layout

```
dotfiles
├── home/          stow packages, linked into ~ by install.sh link
│   ├── niri/        the compositor config and its systemd unit
│   ├── desk/        desk, loka-settings (~/.local/lib/loka_settings), loka-idle, loka-key ... and ~/.local/lib/desk/*.sh
│   ├── rice/        rice, rice-sound, dots, power, plumb, glyph, ql, jail, hotspot, cheat, keys.tsv, math scenes
│   ├── systemd/     loka, power and the evry index timer as user services
│   └── apps bash fastfetch flow fontconfig ghostty gtk nvim rofi tmux zathura
├── src/           programs built by install.sh build
│   ├── loka/        the shell (Rust) · scripts/ · sounds/ · dev/
│   ├── evry/        file index and search (Rust) · rofi tabs (C)
│   ├── theme/       apply.py (OKLCH palette) + templates/ for every program
│   ├── mathwall/    math art scenes (C, OpenGL)
│   ├── art/         mathart.py · worlds.py · sprites.py
│   └── lockscreen/ thorium/ limusic/
├── system/        files install.sh puts under /etc: keyd, memory, network, sddm, wayland
├── assets/        wallpapers, one folder per world
├── tests/         Neovim and niri end-to-end tests
└── docs/          key sheets and their typst sources
```

Not in the repo: Pokémon sprites (`~/.local/share/pokemon-colorscripts`, fetched by `install.sh extras`), your pictures in `~/Pictures/wallpapers`, and your own sounds in `~/.local/share/rice/sounds`.

## Credits

`src/loka/scripts/` and `src/loka/card-outline.png` come from Panacea (MIT, see [`src/loka/LICENSE-panacea`](src/loka/LICENSE-panacea)). The swipe model follows niri's touchpad gestures and Apple's *Designing Fluid Interfaces*.
