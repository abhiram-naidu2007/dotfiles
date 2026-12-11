<div align="center">

<img src="wallpaper/meridian/meridian.png" alt="Meridian world wallpaper" width="100%">

# dotfiles

**An i3 desktop with its own Rust shell, five colour worlds, an e-ink mood, live math wallpapers and a 10 ms file search.**

![Ubuntu 26.04](https://img.shields.io/badge/Ubuntu-26.04-E95420?style=flat-square&logo=ubuntu&logoColor=white)
![X11 + i3](https://img.shields.io/badge/X11-i3-1793D1?style=flat-square&logo=i3&logoColor=white)
![Rust](https://img.shields.io/badge/shell-Rust-B7410E?style=flat-square&logo=rust&logoColor=white)
![C + OpenGL](https://img.shields.io/badge/wallpaper-C%20%2B%20OpenGL-5586A4?style=flat-square&logo=opengl&logoColor=white)
![Neovim](https://img.shields.io/badge/editor-Neovim-57A143?style=flat-square&logo=neovim&logoColor=white)
![RAM](https://img.shields.io/badge/shell%20RAM-~20%20MB-444?style=flat-square)

[Install](#install) · [Keys](#everyday-keys) · [loka shell](#loka--the-shell) · [Worlds and moods](#worlds-and-moods) · [Wallpapers](#wallpapers) · [evry](#evry--file-search) · [Layout](#repository-layout) · [Cost](#what-it-costs)

</div>

---

## Highlights

| | |
|---|---|
| **loka** | One Rust binary is the bar, the dynamic island, the control centre, the notification daemon, the tray host and the clipboard history. About 20 MB of RAM, under 1% CPU at idle. |
| **Worlds** | Meridian, Sakuga, Sumi, Katha, Toon, Fluent and Verse. Each world brings its own hues to every program at once. Sakuga reads its accents from the wallpaper. |
| **hop** | The desktop driven like a Mac: trackpad gestures and hot corners for Spaces and Mission Control, a letter on every window, a mouse pointer moved by keyboard, autotiling. One Rust binary, no root. |
| **Paper mood** | An e-ink look: the wallpaper reprinted in 16 grey levels, and every window passed through a GPU shader with ordered dither, ink spread and paper fibre. |
| **mathwall** | Live wallpapers drawn by the GPU: a temple town at dusk, chaotic attractors, Chladni plates. 1 to 4.5 ms per frame, and asleep whenever a window is open. |
| **evry** | Every file on the disk, searched as you type. 865 000 entries indexed in 2.7 s, about 10 ms per query, no daemon. |
| **One palette** | Built in OKLCH with fixed contrast targets, rendered into i3, ghostty, bash, Neovim, rofi, GTK, zathura, btop, cava, Thorium and limusic. |

## Install

```sh
git clone <this repo> ~/dotfiles && cd ~/dotfiles
./install.sh --dry-run all                          # print what would happen
./install.sh packages link build extras theme user  # the desktop
./install.sh system                                 # optional: SDDM login theme
./install.sh memory                                 # optional: zram swap, no more frozen desktop
./install.sh wayland                                # optional: niri, a Wayland session next to i3
./install.sh tune                                   # optional: boot 5 s faster, fewer wakeups, no crash uploads
```

Each step is idempotent. `link` moves any clashing file to `.backup/<date>/` first. To undo a package: `stow -D -t ~ <pkg>`. Every download is pinned: Neovim by SHA-256, ble.sh and the sprites by commit, Go and Python tools by version; a mismatch stops the install.

<details>
<summary><b>What each step does</b></summary>

| Step | Does |
|---|---|
| `packages` | apt packages for the i3 desktop, pywal16 through uv (sudo) |
| `link` | backs up clashing files, stows every package into `~`, links `loka/bin/*` into `~/.local/bin` |
| `build` | evry, mochi, mathwall, limusic `rice.so`, the loka shell, Neovim language servers and plugins |
| `extras` | Pokémon terminal sprites, a first set of mathematical wallpapers |
| `theme` | generates every colour file from the current wallpaper |
| `user` | default apps, the evry index timer, lock hooks, Thorium flags |
| `system` | SDDM with the Dog Samurai theme (sudo) |
| `memory` | compressed swap in RAM (zram, zstd, up to 8 GB), swap tuned for it, and the kernel's thrashing protection: under memory pressure the biggest job is stopped instead of the desktop freezing. Files in `memory/` (sudo) |
| `wayland` | builds niri and xwayland-satellite from pinned commits and adds "Niri" to the login screen; i3 stays the default. Same keys as i3 (Super+/ lists them), Mission Control on Super+Ctrl+Up, the top-left corner or four fingers up, Alt+Tab with previews. Files in `wayland/`, config in `niri/` (sudo) |

Not in apt: JetBrainsMono Nerd Font, ghostty, Thorium, the limusic AppImage, cargo (rustup.rs), typst, the catppuccin cursor.

</details>

## Everyday keys

| Key | Action |
|---|---|
| <kbd>Super</kbd> <kbd>Space</kbd> | Launcher: **Apps** (no match searches the web). <kbd>Ctrl</kbd> <kbd>Tab</kbd> moves to Files, Web, Calc, Windows, Keys and keeps what you typed |
| <kbd>Super</kbd> <kbd>O</kbd> | **Files**: every file on the disk, as you type |
| <kbd>Super</kbd> <kbd>D</kbd> | **Documents**: PDFs, newest first, open in zathura |
| <kbd>Super</kbd> <kbd>U</kbd> | **Web**: bookmarks of every browser profile, or open and search |
| <kbd>Super</kbd> <kbd>=</kbd> | **Calc**: qalc answers while you type, <kbd>Enter</kbd> copies. `=2^10` works in every tab |
| <kbd>Super</kbd> <kbd>X</kbd> | Control centre. <kbd>Super</kbd> <kbd>N</kbd> notifications · <kbd>Super</kbd> <kbd>Y</kbd> calendar · <kbd>Super</kbd> <kbd>,</kbd> settings · <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>D</kbd> do not disturb |
| <kbd>Super</kbd> <kbd>C</kbd> | Clipboard history (text and images). <kbd>Super</kbd> <kbd>`</kbd> drop-down terminal |
| <kbd>Super</kbd> <kbd>T</kbd> then a letter | Look: <kbd>T</kbd> world switcher (<kbd>←</kbd><kbd>→</kbd> wallpaper, <kbd>↑</kbd><kbd>↓</kbd> world), <kbd>N</kbd> next world, <kbd>A</kbd> math art, <kbd>L</kbd> live on/off, <kbd>S</kbd> next scene, <kbd>C</kbd> desktop cat, <kbd>K</kbd> kaomoji |
| <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>S</kbd> | Screenshot: drag an area or click a window. <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>S</kbd> capture menu · <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>R</kbd> record |
| <kbd>Super</kbd> <kbd>M</kbd> | limusic (YouTube Music). <kbd>Super</kbd> <kbd>F8</kbd> <kbd>F9</kbd> <kbd>F10</kbd> previous, play, next |
| <kbd>Super</kbd> <kbd>Z</kbd> | WhatsApp (ZapFast). <kbd>Super</kbd> <kbd>B</kbd> Thorium, both focus the open window first |
| <kbd>Super</kbd> <kbd>'</kbd> | **hop**: a letter on every window; type it to go there, <kbd>Shift</kbd>+letter swaps |
| <kbd>Super</kbd> <kbd>R</kbd> | Keyboard pointer: two letters to a cell, then click, right-click, drag or scroll |
| <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>↑</kbd> | Mission Control: every workspace as a live picture. <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>↓</kbd> show the desktop |
| <kbd>Super</kbd> <kbd>.</kbd> | Emoji, symbols, kaomoji and snippets; <kbd>Enter</kbd> types the pick into the window |
| <kbd>Super</kbd> <kbd>Alt</kbd> <kbd>F</kbd> | Focus: 25 quiet minutes, countdown in the bar, a chime at the end |
| <kbd>Super</kbd> <kbd>/</kbd> | **Every key and command**, searchable |

The key list is built from the `## text` lines in the i3 config and `rice/.local/share/rice/keys.tsv`. Printed sheets: [`docs/i3-survival.txt`](docs/i3-survival.txt), [`docs/keyboard.md`](docs/keyboard.md), [`docs/git.md`](docs/git.md), [`docs/nvim.md`](docs/nvim.md), [`docs/bash.md`](docs/bash.md). In a terminal: `cheat WORDS`.

## loka · the shell

`loka/shell/` builds one binary, `~/.local/bin/loka`. It draws straight into X11 shared memory with tiny-skia, talks to i3, PipeWire, UPower, NetworkManager, BlueZ, logind, MPRIS and power-profiles-daemon directly, and owns `org.freedesktop.Notifications` and the StatusNotifier watcher.

```
bar ──── workspaces · focused window · stats · tray · Wi-Fi · Bluetooth · volume · battery · power
island ─ clock · toasts · volume / brightness OSD · now playing · hides itself over fullscreen
pages ── Wi-Fi · Bluetooth · audio mixer · battery history · recording · calendar
         notifications · clipboard · settings · power
```

- Every page works from the keyboard: <kbd>Tab</kbd> and arrows move, <kbd>Enter</kbd> acts, <kbd>Esc</kbd> goes back.
- Commands: `loka-key NAME` or `loka msg NAME`, where NAME is one of `controls wifi bluetooth audio battery record recordToggle calendar notifications clipboard settings powermenu worlds worldNext dnd focus close`.
- Start: `loka.service` and `picom.service` (systemd user units in `systemd/`) restart themselves 1 s after a crash; `autostart.sh` restarts both on every i3 start. Logs: `journalctl --user -u loka`. D-Bus starts `loka.service` when a notification arrives and loka is down.
- Wi-Fi (`wifi.rs`, one `nmcli` call per list) and clipboard history (`clip.rs`, on xclip) are native. A new network's password goes to NetworkManager over D-Bus, never on a command line. The clipboard history leaves out password managers (the `x-kde-passwordManagerHint` mark, KeePassXC, Bitwarden, 1Password …) and copies over 24 MB, and its files are readable only by you. Screen recording and the captive-portal check are small scripts in `loka/scripts/`.
- Sounds: one meaning each, one instrument, one key (D major pentatonic), so any two that overlap agree.
  - what arrives: `alert` (the machine needs you now; battery at 5 % says it twice), `notify` (a message), `connect` / `disconnect`, `charge`
  - what you did: `done` (copied, saved), `denied` (that failed), `on` / `off` (mic, Do not Disturb, game mode, caffeine, night light, Wi-Fi, Bluetooth, focus), `recstart` / `recstop`, `screenshot`, `arm` (press again?), `open` / `close`, the volume scale `vol0`..`vol10`
  - reward: `complete` (the focus timer ran out)
  - Silent: what you watch happen (workspaces, windows, gestures, the launcher, wallpapers). Do not Disturb holds back what arrives; what you do still answers. Game mode silences all but `alert`.
  - Scripts say which with the freedesktop `sound-name` hint (`outcome-success`, `outcome-failure`, `button-toggle-on` …) or `suppress-sound`; a notification without a hint is a message.
  - Built in: `loka/sounds/make.py`. Your own: `rice-sound import EVENT FILE`, or `rice-sound kit DIR` for a whole family at once (kept in `~/.local/share/rice/sounds`, never committed).
- Build: `cargo build --release` in `loka/shell/`, then `install -m755 target/release/loka ~/.local/bin/`.
- Test without touching the desktop: `loka/dev/run.sh` opens a nested i3 in Xephyr on `:7`.
- Test the Wi-Fi and brightness code without touching the network or the screen: `dbus-run-session -- loka/dev/bus-test.sh` (a fake NetworkManager and logind on a private bus).

## Worlds and moods

One palette drives everything. `theme/apply.py` turns the world's hues into an OKLCH palette with fixed lightness and contrast targets, then renders every file in `theme/templates/` into `~/.config`.

| World | Character |
|---|---|
| **Meridian** | near-monochrome slate with one red accent; the default |
| **Katha** | deep indigo, gold and rose |
| **Sakuga** | accents read from the wallpaper (pywal16 hues only; lightness and contrast stay fixed) |
| **Sumi** | ink: pure black and white, sharp corners, one seal-red accent |
| **Toon** | plum, sunflower yellow and mint |
| **Fluent** | Mica greys with a breath of blue, a light-blue accent, 8 px corners, motion that decelerates hard |
| **Verse** | comic-book night: hot magenta, a cyan misprint behind every pill, ink borders, slanted shapes, motion held on twos |

| Mood | Look |
|---|---|
| **night** | the world's own theme |
| **paper** | e-ink: neutral paper and ink, the wallpaper reprinted in 16 grey levels, and every window through [`paper.glsl`](picom/.config/picom/shaders/paper.glsl) (16 levels, ordered dither, ink spread, paper fibre). The bar, island and wallpaper stay out of the shader |

`rice world NAME [FILE]` changes the world, `rice mode night|paper|next` the mood. A change reaches open windows at once: loka, i3, ghostty, bash (at the next prompt), Neovim (colorscheme `rice`), zathura, GTK apps, cava, the live wallpaper and the browser's next new tab.

> [!IMPORTANT]
> Never edit generated files (`colors.*`, `starship.toml`, `gtk.css`, `nvim/colors/rice.lua` …). Edit `theme/templates/*` and run `rice`.

## Wallpapers

Two kinds, one switcher. <kbd>Super</kbd> <kbd>T</kbd> shows the current world's pictures and videos as cards; `rice pick` shows live scenes and pictures in one rofi grid.

- **Pictures**: put them in `wallpaper/WORLD/` or `~/Pictures/wallpapers`. `rice wall PATH|next|prev|random`.
- **Live scenes**: one `.frag` file each in `rice/.local/share/mathwall/scenes/` (a new file is a new wallpaper), plus the built-ins of `mathwall/`. `rice scene NAME|next|none`, `rice live on|off|always|toggle`. A scene moves only while the workspace is empty, on mains, with the screen on.
- **Switching**: the new look opens as a soft circle from the island (0.9 s, drawn by mathwall under the windows).

| Scene | What it draws |
|---|---|
| `temple` | a temple town across its tank: a seven-storey gopuram, palms, hills, all mirrored in the water; dusk with oil lamps or dawn with mist and birds |
| `aizawa` `lorenz` `thomas` `halvorsen` `dadras` | one orbit of a chaotic system as a 240 000-vertex line, slowly turning, pulses running along it |
| `harmonograph` `phyllotaxis` | a pendulum figure that keeps retuning itself; a sunflower spiral breathing around the golden angle |
| `chladni` | sand figures on a vibrating plate whose modes drift |
| `verse` | a halftone city under a printed moon; the colour plates never quite register, drawn at 12 fps like animation on twos |
| `bloom` | glass petals around one point, turning so slowly you notice it later (Fluent) |
| `screentone` | manga focus lines over screentone, ink and paper, a red seal |

GPU cost at 1080p (`mathwall --bench 60 --scene NAME`): 1 to 3 ms per frame for the mathematical scenes, about 4.5 ms for `temple`, at 30 fps.

## evry · file search

`evry index` walks the disk (about 865 000 entries in 2.7 s) into one flat file. Each query memory-maps it and runs a SIMD substring scan over every name: about 10 ms, no daemon, nothing kept in RAM. A systemd user timer refreshes the index every 20 minutes at idle priority.

| Query | Means |
|---|---|
| `thesis pdf` | all words match, at least one in the file name. A capital letter makes a word case-sensitive |
| `notes/` `docs/intro` | anything inside a folder named like that |
| `pdf: doc: img: vid: audio: code: zip: dir: file: home: sys: ext:rs *.png` | filters; without a plain word, newest first |

Ranking: name matches beat path matches, your files beat system files and caches, recent and often-opened files rise. In the launcher: <kbd>Enter</kbd> open, <kbd>Shift</kbd> <kbd>Enter</kbd> show in folder, <kbd>Ctrl</kbd> <kbd>Y</kbd> copy path, <kbd>Ctrl</kbd> <kbd>T</kbd> terminal there, <kbd>Ctrl</kbd> <kbd>O</kbd> edit in Neovim. In a terminal: `evry WORDS`, or `ev` in bash for a live fzf search with preview. Settings: `~/.config/evry/config`.

`evry/rofi/` builds the rofi modes: `files.so` and `calc.so` (live tabs that replace the list as the helper answers), `search.so` (the web-search row: `yt gh w te aw pkg maps tr mal dex ai`) and `mouseup` (rofi waits until no mouse button is held).

## hop · gestures, corners and keys

`hop/` builds `~/.local/bin/hop`. `hop.service` runs `hop daemon`: it reads trackpad gestures straight from the X server (XInput 2.4, no root and no `input` group), keeps the hot corners, autotiles, and keeps a small picture of every workspace for Mission Control.

| Gesture or corner | Does (Mac default) |
|---|---|
| three fingers left / right | next / previous workspace, one per swipe; past the last, a new empty one |
| three fingers up / down | Mission Control / a letter on every window |
| four fingers left / right | take the window to the next / previous workspace |
| four fingers up, pinch in | launcher |
| four fingers down, top-right corner | notifications |
| pinch out, bottom-right corner | show the desktop |
| top-left corner | Mission Control |

A swipe moves the way niri's does (`hop/src/motion.rs`): the direction is fixed once one axis clearly leads, a workspace is 20 mm of travel (switched while the fingers move; coming back across the start takes it back), and when the fingers lift, the speed of the last 150 ms is projected to where the motion would stop: past half a step, it counts. So a quick flick from 3 mm works and a slow nudge does nothing. One swipe moves one workspace, as on a Mac, and never wraps round from the last to the first.

Change any of them in `~/.config/hop/hop.conf`, one `NAME COMMAND` per line (`none` turns one off, `i3 ...` is an i3 command). A corner fires after 0.1 s and never over a fullscreen window. `hop tile off` stops autotiling. `HOP_DRY=1 hop daemon` only prints what it would do.

| Command | What it is |
|---|---|
| `hop win` | a letter on every window and hidden tab; <kbd>Shift</kbd> on the letter swaps |
| `hop pointer` | the mouse from the keyboard: cell, sub-cell, <kbd>h</kbd><kbd>j</kbd><kbd>k</kbd><kbd>l</kbd> nudge, click, drag, scroll |
| `hop pick` | colour picker: the pixel's hex goes to the clipboard |
| `hop spaces` | Mission Control: digits go, <kbd>Shift</kbd>+digit takes the window, <kbd>n</kbd> new space |
| `glyph` | emoji (from Python's Unicode tables), symbols, kaomoji, snippets with `{date}` `{clipboard}` |
| `plumb` | <kbd>Super</kbd><kbd>Shift</kbd><kbd>Enter</kbd>: the selected text goes where it belongs (after Plan 9's plumber). `file:42` opens Neovim at that line, a URL the browser, a DOI or arXiv id the paper, `5 km to mi` the answer, `#ff8800` its rgb/hsl, `ls(1)` the man page. <kbd>Ctrl</kbd> instead of <kbd>Shift</kbd> lists every choice. A script or `.desktop` file is shown, never run |
| `jail -- CMD` | runs a program that reads files you did not make so it sees only what you give it (`--read`, `--write`), with no network, X, D-Bus or sudo. Landlock and seccomp, no root. Quick Look runs ffmpeg, pdftoppm, ImageMagick and `file` in it |
| `ql FILE` | Quick Look: pictures, PDF pages, video frames, audio waveform, code, folders. <kbd>Ctrl</kbd> <kbd>I</kbd> in the Files tab |
| `loka msg focus [MIN]` | focus session; right-click its pill to stop |

## More pieces

<details>
<summary><b>Music · limusic</b></summary>

<kbd>Super</kbd> <kbd>M</kbd> shows or hides limusic, started on first use. `limusic/rice.so` is preloaded into it and maps the mood's palette onto limusic's own colour variables: frosted glass, the launcher's gradient on the play button and seek bar, Inter and JetBrains Mono. The stylesheet is watched, so a mood change restyles it live. Its WebKit renders on the Intel GPU; on NVIDIA's EGL it crashed whenever the window was shown or hidden.

</details>

<details>
<summary><b>Neovim</b></summary>

Own config on lazy.nvim: 31 plugins, about 25 ms to start, coloured by the desktop palette. Keys, trainers and a learning ladder: [`docs/nvim.md`](docs/nvim.md).

</details>

<details>
<summary><b>Browser · Thorium</b></summary>

`theme/templates/thorium-*` generate two unpacked extensions into `~/.local/share/thorium-ext`: the colour theme, and a new-tab page (wallpaper, clock, search, bookmark tiles, a wild Pokémon, a harmonograph that draws itself once). The same extension themes text selection and scrollbars on every page. A changed manifest needs a browser restart.

</details>

<details>
<summary><b>Capture</b></summary>

Screenshots go through `slop` (a 2 px frame in the accent colour) and `maim`, straight to `~/Pictures` and the clipboard. Recordings use ffmpeg with the Intel VAAPI encoder: the frame is uploaded, converted and encoded on the GPU, about 19% of one core at 1080p30. x264 is the fallback.

</details>

<details>
<summary><b>Compositor rules · picom</b></summary>

Only managed windows get shadows, rounded corners and motion. Anything that places itself (menus, tooltips, drag icons, the screenshot selection) is shown exactly as drawn, and only the launcher and limusic are blurred. A blur without those rules smeared a box around right-click menus and into area screenshots.

</details>

<details>
<summary><b>Shapes and type</b></summary>

Windows and notifications: 12 px radius. Menus and the launcher: 16 px, everything inside them 12 px. Bar pills: fully round. Text is Inter; the bar, terminal, keys and code are JetBrains Mono. Icons are Papirus (files, apps) and Nerd Font Material glyphs (bar, menus). Menus and workspace switches fade and rise; only opening and closing a window scales it.

</details>

## Repository layout

```
dotfiles
├── loka/          the shell
│   ├── shell/     Rust source of ~/.local/bin/loka
│   ├── bin/       loka-key (command or rofi fallback) · loka-art (album art) · loka-zapfast
│   ├── scripts/   record.sh · captive.sh
│   ├── sounds/    UI sounds, generated by make.py
│   └── dev/       nested Xephyr test session
├── theme/         apply.py (OKLCH palette) + templates/ for every program
├── rice/          rice (worlds, mood, wallpaper, menus) · rice-greet · keys and fit tables · live scenes
├── mathwall/      live wallpaper engine and rice-curtain (C, OpenGL)
├── evry/          file index and search (Rust) · rofi tabs (C)
├── hop/           gestures, hot corners, Mission Control, window letters, keyboard pointer (Rust)
├── i3/            window manager config and scripts
├── picom/         compositor rules and the paper shader
├── rofi/ ghostty/ bash/ nvim/ zathura/ gtk/ fastfetch/ tmux/
├── limusic/       rice.so: limusic in the desktop colours
├── thorium/       browser flags and the YouTube hardware-decode extension
├── art/           mathart.py (wallpapers from mathematics) · worlds.py (Fluent, Verse, manga) · sprites.py
├── mochi/         the desktop cat
├── lockscreen/    lock.sh: one lock for Super+Shift+Esc, idle and suspend
├── sddm/          Dog Samurai login theme
├── wallpaper/     one folder per world
└── docs/          printed key sheets
```

Not in the repo: Pokémon sprites (`~/.local/share/pokemon-colorscripts`, fetched by `install.sh extras`) and the pictures in `~/Pictures/wallpapers`.

## What it costs

| Always running | Cost |
|---|---|
| loka | about 20 MB, under 1% CPU idle |
| picom | blur only on rofi and limusic; the paper shader only in paper mood |
| xsettingsd | idle, 3 MB |
| mathwall | only when live is on, and asleep unless the workspace is empty |
| terminal greeting | 3 ms |

Measure it instead of trusting this table: `deskbench 60` (leave the machine alone, on battery for watts) prints the CPU and memory of the desktop processes, interrupts per second, how deep the CPU sleeps and whether the NVIDIA GPU stayed off. Run it once in i3 and once in niri; `deskbench --history` puts the runs side by side.

## Notes

- Something broke: `dots doctor` lists failing checks and dead services, the uncommitted edits and last commits in that area, and how to undo one (`dots undo <hash>`).
- Check everything after edits: `make check` (also runs as the git pre-commit hook). `make e2e` (or `dots e2e`, about 1 min) presses real keys in a hidden Neovim and a hidden i3 and fails when a key stops doing its job. Reload i3 with <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>C</kbd>.
- Preview a palette without applying it: `theme/apply.py --check --world sakuga IMAGE`.
- Roll back to XFCE: choose "Xfce Session" in SDDM; nothing there was modified.
- `loka/scripts/` and `loka/card-outline.png` come from Panacea (MIT, see [`loka/LICENSE-panacea`](loka/LICENSE-panacea)).
