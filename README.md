<div align="center">

<img src="assets/wallpaper/signal/signal.png" alt="Signal world wallpaper" width="100%">

# dotfiles

**My laptop, set up the way I always wanted a computer to feel.**

</div>

I spend most of my day on this machine, so I made it mine. It runs Ubuntu 26.04 with niri on Wayland. Out of the box Linux is either fast and ugly or pretty and slow. I wanted fast *and* beautiful, with the little touches a Mac gets right. Whenever the thing I wanted didn't exist, or existed but was slow, I wrote it.

You probably shouldn't install all of it as-is. Take the pieces you like.

## What's here

**niri** arranges windows in columns that scroll sideways, like a long strip of paper. Workspaces stack up and down. One window fills the screen, and a second one splits it in half. No dragging windows around by hand.

**loka** is the shell, written in Rust. It's the bar, a dynamic island (like the iPhone's), the control centre, notifications, the tray and the clipboard history, all in one program using about 30 MB.

**Settings** (Super+I) is a proper settings app for Wi-Fi, Bluetooth, sound, displays, keyboard, trackpad and the rest. Every change is checked before it's applied, so one bad value can't break the desktop.

**evry** finds any file on the disk as you type: about 865,000 files, about 10 ms a search, and no background service eating memory.

**[lekha](https://github.com/abhiram-naidu2007/lekha)** is my notes app for typing, handwriting and scribbling on PDFs. It lives in its own repo, and the installer builds it from `~/lekha`.

**Worlds** are four complete looks that restyle every program at once:

| | |
|---|---|
| **Signal** | graphite and one red accent. Quiet and exact. The default |
| **Velvet** | deep indigo, gold and rose, with Telugu letterforms |
| **Prism** | takes its colours from whatever wallpaper you drop in |
| **Noir** | pure black and white, sharp corners, one seal-red accent |

There's also a cream **paper** mood for reading at night.

**Sounds** are a small set, all in one musical key, where every sound means one thing. Rising means yes, falling means no. Things that happen to you call out; things you did answer back. Do Not Disturb silences the first kind but never the second.

The rest (Neovim, ghostty, bash, tmux, rofi, zathura) is set up to match.

## Rules I hold it to

- **Nothing freezes.** If memory runs out, the biggest job gets stopped, not the desktop.
- **Everything is measured.** "Fast" means a number: the shell's memory, search time, boot time and whether the NVIDIA card stayed asleep (`deskbench` checks).
- **Nothing unpinned.** Every download is checked against a hash, commit or version, and the install stops on a mismatch.
- **Tests never touch the real desktop.** They run in hidden displays with their own everything.
- **Secrets stay secret.** Wi-Fi passwords never go through a command line, the clipboard history ignores password managers, and every commit is scanned for keys first.

## Install

```sh
git clone https://github.com/abhiram-naidu2007/dotfiles ~/dotfiles && cd ~/dotfiles
./install.sh --dry-run all   # shows what it would do, changes nothing
./install.sh all
```

Log out and pick **Niri** at the login screen. You can run the installer again whenever you like. Anything of yours that's in the way gets backed up to `~/.local/state/dotfiles/backup/` first. The top of `install.sh` lists the steps if you only want one, like `./install.sh theme`.

## Keys worth knowing

Super is the Windows key. **Super+/** shows them all.

| Key | Does |
|---|---|
| Super+Space | Launcher: apps, files, web, calculator and windows (Ctrl+Tab to switch) |
| Super+O | Find any file |
| Super+A S D F G | Workspaces 1 to 5, right on the home row |
| Super+X · N · I | Control centre · notifications · Settings |
| Super+C · Super+. | Clipboard history · emoji and symbols |
| Super+Shift+N · Super+Alt+N | Notes · a quick note from anywhere |
| PrtSc · Super+Shift+S | Screenshot the screen · an area |
| Super+Esc | Power menu |

Caps Lock is Esc when you tap it and Ctrl when you hold it. Holding Right Alt turns `h j k l` into arrow keys in every program. On the trackpad, three fingers move between windows and workspaces, four open the overview, and swipes follow your fingers like on a Mac.

## Changing the look

```sh
rice world velvet          # signal, velvet, prism or noir
rice mode paper            # paper to read, night for normal
rice wall ~/Pictures/x.png # any picture; Prism recolours everything to match
```

Every open window changes at once. The colours come from `src/theme/templates/`, so edit those and never the generated files.

## When something feels off

```sh
dots doctor   # what's broken, what crashed, which builds are older than their source
make check    # every linter and the secret scan (also runs before each commit)
make e2e      # real key presses in a hidden Neovim and a hidden niri
```

## Where things live

```
home/     config, linked into ~
src/      programs I wrote: loka, evry, theme, mathwall, ...
system/   the few files that go under /etc
assets/   wallpapers, one folder per world
docs/     printable cheat sheets for the keyboard, Neovim, git and bash
tests/    the hidden Neovim and niri tests
```

## Thanks

Some scripts in `src/loka/scripts/` started life in Panacea (MIT, see `src/loka/LICENSE-panacea`). The trackpad feel follows niri's gestures and Apple's *Designing Fluid Interfaces* talk.
