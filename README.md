<div align="center">

<img src="assets/wallpaper/signal/signal.png" alt="Signal world wallpaper" width="100%">

# dotfiles

My Linux desktop: as smooth as a Mac, fast, and it looks like nothing else.

</div>

This is everything I run on my laptop (Ubuntu 26.04 with niri on Wayland), in one place. Most of it I wrote myself, because the things I wanted didn't exist or were too slow. It isn't meant to be copied as-is, but take any piece you like.

## What's in it

- **niri**, the window manager. Windows sit in columns that scroll sideways, workspaces go up and down, and a lone window fills the screen.
- **loka**, the shell. A single Rust program is the bar, the dynamic island, the control centre, notifications, the tray and the clipboard history. About 30 MB of memory and under 1% CPU when idle.
- **Settings**, a real settings app (Super+I) with Wi-Fi, Bluetooth, sound, displays, keyboard, trackpad and more. It checks every change with `niri validate`, so a bad value never breaks the desktop.
- **evry**, file search. It finds any file on the disk as you type (around 865,000 files, about 10 ms a search) with no background service.
- **[lekha](https://github.com/abhiram-naidu2007/lekha)**, my notes app for typing and handwriting. It lives in its own repo, and `install.sh` builds it from `~/lekha`.
- **Worlds**, four colour themes (Signal, Velvet, Prism, Noir) that restyle every program at once, plus a cream "paper" mood for reading. Prism takes its colours from your wallpaper.
- **Sounds**, one small set where every sound means one thing: rising means yes, falling means no.
- Neovim, ghostty, bash, tmux, rofi and zathura, all set up to match.

## Install

```sh
git clone https://github.com/abhiram-naidu2007/dotfiles ~/dotfiles && cd ~/dotfiles
./install.sh --dry-run all   # shows what it would do and changes nothing
./install.sh all
```

Then log out and pick **Niri** at the login screen.

Every step is safe to run again. Any file of yours that's in the way is backed up to `~/.local/state/dotfiles/backup/` first. Every download is pinned to a hash, commit or version, and the install stops if anything doesn't match. To run one step on its own, use `./install.sh link`, `build` or `theme`; the top of `install.sh` lists them all.

## Keys worth knowing

Super is the Windows key. **Super+/** shows every key, and Settings › Keyboard Shortcuts lets you search them.

| Key | Does |
|---|---|
| Super+Space | Launcher: apps, files, web, calculator and windows (Ctrl+Tab to switch) |
| Super+O | Find any file |
| Super+A S D F G | Workspaces 1 to 5 |
| Super+X · N · I | Control centre · notifications · Settings |
| Super+C · Super+. | Clipboard history · emoji and symbols |
| Super+Shift+N · Super+Alt+N | Notes · a quick note from anywhere |
| PrtSc · Super+Shift+S | Screenshot of the screen · of an area |
| Super+Esc | Power menu |

Caps Lock is Esc when you tap it and Ctrl when you hold it. Holding Right Alt turns `h j k l` into arrow keys everywhere. Trackpad gestures work like on a Mac: three fingers move between windows and workspaces, four open the overview.

## Changing the look

```sh
rice world velvet        # signal, velvet, prism or noir
rice mode paper          # paper for reading, night for normal
rice wall ~/Pictures/x.png
```

Every open window updates at once. The colours come from `src/theme/templates/`. Edit those, never the generated files.

## Keeping it healthy

```sh
dots doctor    # what's broken, what crashed, and which builds are older than their source
make check     # every linter and the secret scan (this also runs before each commit)
make e2e       # real key presses in a hidden Neovim and a hidden niri
```

Tests never touch the desktop you're using: they run on their own hidden displays.

## Safety

Files I don't trust open inside `jail`, which gives a program only the files you name and no network. Wi-Fi passwords go to NetworkManager directly, never through a command line. The clipboard history skips password managers. Under memory pressure the biggest job gets stopped instead of the whole desktop freezing.

## Where things are

```
home/     config, linked into ~ (niri, loka helpers, nvim, rofi, ...)
src/      programs I wrote: loka, evry, theme, mathwall, ...
system/   the few files that go under /etc
assets/   wallpapers, one folder per world
docs/     printable key sheets for the keyboard, Neovim, git and bash
tests/    the hidden Neovim and niri tests
```

## Thanks

Some scripts in `src/loka/scripts/` started in Panacea (MIT, see `src/loka/LICENSE-panacea`). The trackpad swipes follow niri's gestures and Apple's *Designing Fluid Interfaces* talk.
