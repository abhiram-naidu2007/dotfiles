<div align="center">

<img src="wallpaper/signal/signal.png" alt="Signal world wallpaper" width="100%">

# dotfiles

**A Linux desktop that works like a Mac and looks like nothing else.**<br>
i3 and niri, one Rust shell, trackpad gestures, a sound for every meaning, four colour worlds, live math wallpapers, a 10 ms file search.

![Ubuntu 26.04](https://img.shields.io/badge/Ubuntu-26.04-E95420?style=flat-square&logo=ubuntu&logoColor=white)
![X11 + i3](https://img.shields.io/badge/X11-i3-1793D1?style=flat-square&logo=i3&logoColor=white)
![Wayland + niri](https://img.shields.io/badge/Wayland-niri-6E56CF?style=flat-square&logo=wayland&logoColor=white)
![Rust](https://img.shields.io/badge/shell-Rust-B7410E?style=flat-square&logo=rust&logoColor=white)
![C + OpenGL](https://img.shields.io/badge/wallpaper-C%20%2B%20OpenGL-5586A4?style=flat-square&logo=opengl&logoColor=white)
![Neovim](https://img.shields.io/badge/editor-Neovim-57A143?style=flat-square&logo=neovim&logoColor=white)
![RAM](https://img.shields.io/badge/shell%20RAM-~20%20MB-444?style=flat-square)

[Install](#install) · [Keys](#everyday-keys) · [Trackpad](#trackpad-and-mouse) · [loka](#loka--the-shell) · [Sounds](#sounds) · [Worlds](#worlds-and-moods) · [evry](#evry--file-search) · [hop](#hop--gestures-corners-and-keys) · [Safety](#safety) · [Health](#health-and-tests) · [Layout](#repository-layout)

</div>

---

## Highlights

| | |
|---|---|
| **Two sessions, one desktop** | i3 on X11 (the default) and niri on Wayland, picked at login. Same keys, same bar, same colours, same sounds. Neither touches the other. |
| **loka** | One Rust binary is the bar, the dynamic island, the control centre, the notification daemon, the tray host and the clipboard history, on X11 and on Wayland. About 20 MB of its own memory, under 1 % CPU at idle. |
| **Like a Mac** | Natural scrolling, two-finger right click, macOS's pointer curve, three-finger swipes that follow the fingers, Mission Control, hot corners, Quick Look, and on niri Alt+Tab with previews. |
| **Sounds with meaning** | 16 sounds, one instrument, one key. Rising is yes, falling is no; what you did answers, what arrives calls. Do not Disturb and game mode know the difference. |
| **Worlds** | Signal, Velvet, Prism and Noir: each brings its own colours, type and motion to every program at once. A paper mood turns every window into e-ink. |
| **mathwall** | Live wallpapers drawn by the GPU: a temple town at dusk, chaotic attractors, Chladni plates. 1 to 4.5 ms per frame, asleep whenever a window is open. |
| **evry** | Every file on the disk, searched as you type: 865 000 entries indexed in 2.7 s, about 10 ms per query, no daemon. |
| **Safe by default** | Untrusted files open in a Landlock jail, passwords never reach a command line or the clipboard history, every download is pinned, power profiles switch themselves. |

## Install

```sh
git clone https://github.com/abhiram-naidu2007/dotfiles ~/dotfiles && cd ~/dotfiles
./install.sh --dry-run all                          # print what would happen, change nothing
./install.sh packages link build extras theme user  # the desktop
./install.sh system                                 # SDDM login theme, keyd (Caps Lock, Right Alt layer)
./install.sh memory                                 # zram swap: no more frozen desktop
./install.sh wayland                                # niri, a Wayland session next to i3
./install.sh tune                                   # boot 5 s faster, fewer wakeups, no crash uploads
```

Log out and pick **i3** or **Niri** at the login screen. Every step can run again safely. `link` moves any clashing file to `.backup/<date>/` first; `stow -D -t ~ <pkg>` undoes one package. Every download is pinned (Neovim by SHA-256, ble.sh, niri and the sprites by commit, Go and Python tools by version), and a mismatch stops the install.

<details>
<summary><b>What each step does</b></summary>

| Step | Does |
|---|---|
| `packages` | apt packages for the i3 desktop, pywal16 through uv (sudo) |
| `link` | backs up clashing files, stows every package into `~`, links `loka/bin/*` into `~/.local/bin` |
| `build` | evry, mochi, mathwall, limusic `rice.so`, loka, hop, Neovim language servers and plugins. These are copies: after a source change run it again (`dots doctor` says when) |
| `extras` | Pokémon terminal sprites, a first set of mathematical wallpapers |
| `theme` | generates every colour file from the current wallpaper |
| `user` | default apps, the evry index timer, lock hooks, Thorium flags |
| `system` | SDDM with the Dog Samurai theme; keyd and its touchpad quirk (sudo) |
| `memory` | compressed swap in RAM (zram, zstd, up to 8 GB), swap tuned for it, and the kernel's thrashing protection: under memory pressure the biggest job is stopped instead of the desktop freezing (sudo) |
| `wayland` | builds niri and xwayland-satellite from pinned commits and adds "Niri" to the login screen; i3 stays the default (sudo) |
| `tune` | turns off what slows the boot and wakes the CPU for nothing (a network wait with no printers, crash uploads) (sudo) |

Not in apt: JetBrainsMono Nerd Font, ghostty, Thorium, the limusic AppImage, cargo (rustup.rs), typst, the catppuccin cursor.

</details>

## Everyday keys

<kbd>Super</kbd> is the Windows key. <kbd>Super</kbd> <kbd>/</kbd> lists **every** key and command, searchable; `cheat WORDS` does the same in a terminal.

| Key | Action |
|---|---|
| <kbd>Super</kbd> <kbd>Space</kbd> | Launcher: Apps. <kbd>Ctrl</kbd> <kbd>Tab</kbd> moves to Files, Web, Calc, Windows and Keys and keeps what you typed |
| <kbd>Super</kbd> <kbd>O</kbd> · <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>O</kbd> | Any file on the disk, as you type · PDFs, newest first |
| <kbd>Super</kbd> <kbd>U</kbd> · <kbd>Super</kbd> <kbd>=</kbd> | Web: bookmarks of every browser profile, or search · Calculator (`=2^10` works in every tab) |
| <kbd>Super</kbd> <kbd>W</kbd> · <kbd>Super</kbd> <kbd>'</kbd> | Any window by name · a letter on every window, type it to go there |
| <kbd>Super</kbd> <kbd>R</kbd> | Hints: letters on every link and button in the browser; elsewhere the keyboard pointer |
| <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>↑</kbd> · <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>↓</kbd> | Mission Control · show the desktop |
| <kbd>Super</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd> <kbd>F</kbd> <kbd>G</kbd> | Workspaces 1 to 5 from the home row (<kbd>Caps</kbd> held takes the window along). <kbd>Super</kbd> <kbd>Tab</kbd> flips back |
| <kbd>Super</kbd> <kbd>X</kbd> · <kbd>N</kbd> · <kbd>Y</kbd> · <kbd>I</kbd> | Control centre · notifications · calendar · quick settings |
| <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>D</kbd> · <kbd>Super</kbd> <kbd>Alt</kbd> <kbd>F</kbd> | Do not disturb · focus: 25 quiet minutes, a chime at the end |
| <kbd>Super</kbd> <kbd>C</kbd> · <kbd>Super</kbd> <kbd>.</kbd> | Clipboard history · emoji, symbols, kaomoji and snippets |
| <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>Enter</kbd> | Plumb: the selected text goes where it belongs (`file:42` to Neovim, a URL, a DOI, `5 km to mi`, `#ff8800`) |
| <kbd>PrtSc</kbd> · <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>S</kbd> · <kbd>Super</kbd> <kbd>PrtSc</kbd> | Whole screen · an area or a window · capture menu. <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>R</kbd> records |
| <kbd>Super</kbd> <kbd>B</kbd> · <kbd>Z</kbd> · <kbd>M</kbd> · <kbd>E</kbd> | Thorium · WhatsApp · music · files: each goes to the open window first |
| <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>T</kbd> then a letter | Look: <kbd>T</kbd> worlds, <kbd>N</kbd> next world, <kbd>A</kbd> math art, <kbd>L</kbd> live on/off, <kbd>S</kbd> next scene, <kbd>C</kbd> desktop cat, <kbd>K</kbd> kaomoji |
| <kbd>Super</kbd> <kbd>P</kbd> then a letter | Displays: <kbd>M</kbd> mirror, <kbd>E</kbd> extend, <kbd>O</kbd> monitor only, <kbd>L</kbd> laptop only |
| <kbd>Super</kbd> <kbd>Ctrl</kbd> <kbd>P</kbd> · <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>P</kbd> | Power profile · colour picker |
| <kbd>Super</kbd> <kbd>Esc</kbd> · <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>Esc</kbd> | Power menu · lock |

Caps Lock is Esc when tapped and Ctrl when held; Right Alt held turns `h j k l` into arrows in every program (keyd, below X and Wayland). Printed sheets in [`docs/`](#docs).

## Trackpad and mouse

| | i3 (hop) | niri |
|---|---|---|
| Three fingers sideways | next / previous workspace | through the columns |
| Three fingers up / down | Mission Control / a letter on every window | through the workspaces |
| Four fingers up / down | launcher / notifications | overview |
| Four fingers sideways | take the window to the next workspace | |
| Pinch in / out | launcher / show the desktop | |
| Corners | top-left Mission Control, top-right notifications, bottom-right desktop | top-left overview |

Everywhere: natural scrolling (the content follows the fingers, and the wheel), two-finger click is a right click, three-finger click a middle click, typing turns the pad off for a moment. On i3 the pointer moves on macOS's own acceleration curve.

A swipe moves the way a Mac's does (`hop/src/motion.rs`, after niri's): the direction is fixed once one axis clearly leads, a workspace is 20 mm of travel and switches while the fingers move, coming back across the start takes it back, and on lifting the speed of the last 150 ms is projected to where the motion would stop. A quick flick from 3 mm works; a slow nudge does nothing. One swipe is one workspace, and it never wraps round.

## loka · the shell

`loka/shell/` builds one binary, `~/.local/bin/loka`. It draws with tiny-skia into X11 shared memory or a Wayland layer surface, talks to i3 or niri, PipeWire, UPower, NetworkManager, BlueZ, logind, MPRIS and power-profiles-daemon directly, and owns `org.freedesktop.Notifications` and the StatusNotifier watcher.

```
bar ──── workspaces · focused window · stats · tray · Wi-Fi · Bluetooth · volume · battery · power
island ─ clock · toasts · volume / brightness OSD · now playing · REC · focus countdown · hides over fullscreen
pages ── Wi-Fi · Bluetooth · audio mixer · battery history · recording · calendar
         notifications · clipboard · settings · power
```

- Every page works from the keyboard: <kbd>Tab</kbd> and arrows move, <kbd>Enter</kbd> acts, <kbd>Esc</kbd> goes back.
- Commands: `loka-key NAME` or `loka msg NAME`, where NAME is one of `controls wifi bluetooth audio battery record recordToggle calendar notifications clipboard settings powermenu worlds worldNext dnd focus close`.
- `loka.service` restarts itself 1 s after a crash, and D-Bus starts it when a notification arrives while it is down. Logs: `journalctl --user -u loka`.
- A new network's password goes to NetworkManager over D-Bus, never on a command line. The clipboard history leaves out password managers (KeePassXC, Bitwarden, 1Password and anything marked `x-kde-passwordManagerHint`) and copies over 24 MB, and its files are readable only by you.
- Build: `cargo build --release` in `loka/shell/`, then `install -m755 target/release/loka ~/.local/bin/`.
- Try it without touching the desktop: `loka/dev/run.sh` (a nested i3 in Xephyr on `:7`), `dbus-run-session -- loka/dev/bus-test.sh` (a fake NetworkManager and logind on a private bus).

## Sounds

One meaning per sound, one instrument, one key (D major pentatonic), so any two that overlap still agree. Rising means yes or on, falling means no or off.

| Kind | Sounds |
|---|---|
| **What arrives** (calls you) | `alert` the machine needs you now (battery at 5 % says it twice) · `notify` a message · `connect` / `disconnect` a device · `charge` |
| **What you did** (answers you) | `done` copied, saved · `denied` that failed · `on` / `off` mic, Do not Disturb, game mode, caffeine, night light, Wi-Fi, Bluetooth, focus · `recstart` / `recstop` · `screenshot` · `arm` press again to confirm · `open` / `close` · the volume scale `vol0`…`vol10` |
| **Reward** | `complete` the focus timer ran out |
| **Silent** | what you watch happen: workspaces, windows, gestures, the launcher, wallpapers |

Do not Disturb holds back what arrives; what you do still answers. Game mode silences everything but `alert`. Frequent sounds rotate through three takes, a quieter sound waits for a more important one, and the samples sit in PipeWire's cache, so a sound costs no process and no file read.

A script picks its sound with the freedesktop `sound-name` hint (`outcome-success`, `outcome-failure`, `button-toggle-on`, …) or turns it off with `suppress-sound`; a notification without a hint is a message. The built-in set is synthesized by `loka/sounds/make.py`. Use your own with `rice-sound import EVENT FILE`, or a whole family at once with `rice-sound kit DIR`; they are tuned to the key and kept in `~/.local/share/rice/sounds`, never committed. `rice-sound reset all` goes back.

## Worlds and moods

One palette drives everything. `theme/apply.py` turns the world's hues into an OKLCH palette with fixed lightness and contrast targets, then renders every file in `theme/templates/` into i3, niri, ghostty, bash, Neovim, rofi, GTK, zathura, btop, cava, Thorium and limusic.

| World | Character |
|---|---|
| **Signal** | graphite and one red signal: near-monochrome, mono type, quick and exact. The default |
| **Velvet** | deep indigo, gold and rose: lacquered pills, Telugu letterforms, a slow sway |
| **Prism** | the wallpaper's own colours (its hues only; lightness and contrast stay fixed), slanted and bold. Drop any picture in and the whole desktop follows it |
| **Noir** | ink: pure black and white, sharp corners, one seal-red accent |

| Mood | Look |
|---|---|
| **night** | the world's own theme |
| **paper** | e-ink: neutral paper and ink, the wallpaper reprinted in 16 grey levels, and every window through [`paper.glsl`](picom/.config/picom/shaders/paper.glsl) (ordered dither, ink spread, paper fibre). The bar, island and wallpaper stay out of the shader |

`rice world NAME [FILE]` changes the world, `rice mode night|paper|next` the mood. Open windows change at once: loka, i3, ghostty, bash (at the next prompt), Neovim, zathura, GTK apps, cava, the live wallpaper and the browser's next new tab.

> [!IMPORTANT]
> Never edit generated files (`colors.*`, `starship.toml`, `gtk.css`, `nvim/colors/rice.lua` …). Edit `theme/templates/*` and run `rice`.

<details>
<summary><b>Wallpapers and live scenes</b></summary>

<kbd>Super</kbd> <kbd>Shift</kbd> <kbd>T</kbd> <kbd>T</kbd> shows the current world's pictures and videos as cards; `rice pick` shows live scenes and pictures in one grid.

- **Pictures**: put them in `wallpaper/WORLD/` or `~/Pictures/wallpapers`. `rice wall PATH|next|prev|random`.
- **Live scenes**: one `.frag` file each in `rice/.local/share/mathwall/scenes/` (a new file is a new wallpaper), plus the built-ins of `mathwall/`. `rice scene NAME|next|none`, `rice live on|off|always|toggle`. A scene moves only while the workspace is empty, on mains, with the screen on.
- **Switching**: the new look opens as a soft circle from the island (0.9 s, drawn under the windows).

| Scene | What it draws |
|---|---|
| `temple` | a temple town across its tank: a seven-storey gopuram, palms, hills, mirrored in the water; dusk with oil lamps or dawn with mist and birds |
| `aizawa` `lorenz` `thomas` `halvorsen` `dadras` | one orbit of a chaotic system as a 240 000-vertex line, slowly turning, pulses running along it |
| `harmonograph` `phyllotaxis` | a pendulum figure that keeps retuning itself; a sunflower spiral breathing around the golden angle |
| `chladni` | sand figures on a vibrating plate whose modes drift |
| `screentone` | manga focus lines over screentone, ink and paper, a red seal (Noir) |

GPU cost at 1080p (`mathwall --bench 60 --scene NAME`): 1 to 3 ms per frame for the mathematical scenes, about 4.5 ms for `temple`, at 30 fps.

</details>

## evry · file search

`evry index` walks the disk (about 865 000 entries in 2.7 s) into one flat file. Each query memory-maps it and runs a SIMD substring scan over every name: about 10 ms, no daemon, nothing kept in RAM. A systemd timer refreshes the index every 20 minutes at idle priority. Details: [`evry/README.md`](evry/README.md).

| Query | Means |
|---|---|
| `thesis pdf` | all words match, at least one in the file name. A capital letter makes a word case-sensitive |
| `notes/` `docs/intro` | anything inside a folder named like that |
| `pdf: doc: img: vid: audio: code: zip: dir: file: home: sys: ext:rs *.png` | filters; without a plain word, newest first |

In the launcher: <kbd>Enter</kbd> open, <kbd>Shift</kbd> <kbd>Enter</kbd> show in folder, <kbd>Ctrl</kbd> <kbd>I</kbd> Quick Look, <kbd>Ctrl</kbd> <kbd>Y</kbd> copy path, <kbd>Ctrl</kbd> <kbd>T</kbd> terminal there, <kbd>Ctrl</kbd> <kbd>O</kbd> edit in Neovim. In a terminal: `evry WORDS`, or `ev` for a live search with preview.

## hop · gestures, corners and keys

`hop/` builds `~/.local/bin/hop`. On i3, `hop.service` reads trackpad gestures straight from the X server (XInput 2.4, no root, no `input` group), keeps the hot corners, autotiles, and keeps a small picture of every workspace for Mission Control. Change any gesture or corner in `~/.config/hop/hop.conf`, one `NAME COMMAND` per line (`none` turns one off). `hop tile off` stops autotiling; `HOP_DRY=1 hop daemon` only prints what it would do.

| Command | What it is |
|---|---|
| `hop win` | a letter on every window and hidden tab; <kbd>Shift</kbd> on the letter swaps |
| `hint` | <kbd>Super</kbd> <kbd>R</kbd>: in the browser, letters on links, buttons and fields; elsewhere the keyboard pointer |
| `hop pointer` | the mouse from the keyboard: cell, sub-cell, <kbd>h</kbd><kbd>j</kbd><kbd>k</kbd><kbd>l</kbd> nudge, click, drag, scroll |
| `hop spaces` | Mission Control: digits go, <kbd>Shift</kbd>+digit takes the window, <kbd>n</kbd> new space |
| `hop pick` | colour picker: the pixel's hex goes to the clipboard |
| `glyph` | emoji (from Python's Unicode tables), symbols, kaomoji, snippets with `{date}` `{clipboard}` |
| `plumb` | the selected text goes where it belongs (after Plan 9's plumber). <kbd>Ctrl</kbd> instead of <kbd>Shift</kbd> lists every choice. A script or `.desktop` file is shown, never run |
| `ql FILE` | Quick Look: pictures, PDF pages, video frames, audio waveform, code, folders |
| `desk` | one command for both sessions: clipboard, typing, window title and size, raise or start an app |
| `power` | power profiles by themselves: performance on mains, balanced on battery, saver at 20 %. Your choice lasts until the next plug or unplug; `power run CMD` holds one for a job |

## Safety

- **Untrusted files run in a jail.** `jail -- CMD` gives a program only the files you name (`--read`, `--write`) and no network, X, D-Bus or sudo (Landlock and seccomp, no root). Quick Look runs ffmpeg, pdftoppm, ImageMagick and `file` in it.
- **Secrets stay out of sight.** Wi-Fi passwords go over D-Bus, never on a command line; the clipboard history skips password managers; `make check` runs gitleaks before every commit.
- **Nothing unpinned.** Every download is checked against a hash, a commit or a version.
- **Tests never touch the live desktop.** They run on their own hidden displays, runtime folders and D-Bus; a nested i3 or niri cannot move the real session's services.
- **Memory pressure stops the biggest job, not the desktop** (`install.sh memory`).

## Health and tests

```sh
dots doctor      # failing checks, dead services, recent errors, installed builds older than their source
make check       # every linter and the secret scan, also the pre-commit hook (about 5 s)
make e2e         # presses real keys in a hidden Neovim, a hidden i3 and a hidden niri (about 2 min)
deskbench 60     # CPU, memory and wakeups of the desktop itself, and whether the NVIDIA GPU slept
```

`dots undo <hash>` takes one commit back. Reload i3 with <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>C</kbd>. Preview a palette without applying it: `theme/apply.py --check --world prism IMAGE`. Roll back to XFCE: pick "Xfce Session" at login; nothing there was changed.

## What it costs

| Always running | Cost |
|---|---|
| loka | about 20 MB, under 1 % CPU idle |
| hop (i3 only) | about 4 MB, wakes only on gestures and corners |
| picom (i3 only) | blur only on the launcher and limusic; the paper shader only in paper mood |
| mathwall | only when live is on, and asleep unless the workspace is empty |
| sounds | samples in PipeWire's cache; nothing runs between sounds |
| terminal greeting | 3 ms |

Measured on an i5-13420H on mains: the whole desktop stack takes 0.73 % of one core and 322 MB, the CPU reaches its deepest sleep state 90 % of the time and the NVIDIA GPU stays off. Measure your own with `deskbench`.

## Docs

| Sheet | For |
|---|---|
| [`docs/i3-survival.txt`](docs/i3-survival.txt) | the desktop on one page: open, find, windows, workspaces, trackpad, capture, look |
| [`docs/keyboard.md`](docs/keyboard.md) | Caps Lock and the Right Alt layer, tmux, speed habits |
| [`docs/nvim.md`](docs/nvim.md) | Neovim keys, trainers and a learning ladder |
| [`docs/git.md`](docs/git.md) · [`docs/bash.md`](docs/bash.md) | git and gh · bash |

Printable versions: `make -C docs/typst` writes PDFs to `docs/pdf/` (needs `typst`); <kbd>Super</kbd> <kbd>Shift</kbd> <kbd>O</kbd> finds them.

## Repository layout

```
dotfiles
├── loka/          the shell: shell/ (Rust) · bin/ (loka-key, loka-art, loka-zapfast) · scripts/ · sounds/ · dev/
├── hop/           gestures, hot corners, Mission Control, window letters, keyboard pointer (Rust)
├── evry/          file index and search (Rust) · rofi tabs (C)
├── mathwall/      live wallpaper engine and rice-curtain (C, OpenGL)
├── theme/         apply.py (OKLCH palette) + templates/ for every program
├── rice/          rice · rice-sound · dots · desk · power · plumb · glyph · ql · jail · hint · cheat · keys.tsv · live scenes
├── i3/  niri/     the two sessions: config and scripts
├── picom/         compositor rules and the paper shader (i3)
├── keyd/          Caps Lock, the Right Alt layer, the touchpad quirk
├── systemd/       loka, hop, picom, power and the evry index timer as user services
├── memory/        zram and kernel tuning (install.sh memory)
├── wayland/       portals and NVIDIA profile for niri (install.sh wayland)
├── rofi/ ghostty/ bash/ nvim/ zathura/ gtk/ tmux/ fastfetch/ fontconfig/ thorium/ limusic/
├── art/           mathart.py (wallpapers from mathematics) · worlds.py · sprites.py
├── mochi/         the desktop cat
├── lockscreen/    one lock for the key, idle and suspend
├── sddm/          Dog Samurai login theme
├── wallpaper/     one folder per world
├── tests/         nvim, i3 and niri end-to-end tests
└── docs/          key sheets, their typst sources and research notes
```

Not in the repo: Pokémon sprites (`~/.local/share/pokemon-colorscripts`, fetched by `install.sh extras`), your pictures in `~/Pictures/wallpapers`, and your own sounds in `~/.local/share/rice/sounds`.

## Credits

`loka/scripts/` and `loka/card-outline.png` come from Panacea (MIT, see [`loka/LICENSE-panacea`](loka/LICENSE-panacea)). The swipe model follows niri's touchpad gestures and Apple's *Designing Fluid Interfaces*.
