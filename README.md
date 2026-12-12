<div align="center">

<img src="assets/wallpaper/signal/signal.png" alt="Signal world wallpaper" width="100%">

# dotfiles

**My laptop. It's faster than yours and it knows it.**

</div>

This is everything I run on my laptop: Ubuntu 26.04, niri on Wayland, and an unreasonable number of things I wrote myself because the existing ones were slow, ugly, or both.

Linux out of the box gives you a choice: fast and ugly, or pretty and slow. I refused to pick. This repo is what happens when you're stubborn about that for long enough.

Don't install all of it blindly. It's set up for *me*. Steal the parts you like. That's what they're for.

## What's in here

**niri** puts windows in columns that scroll sideways, like an endless strip of paper. Workspaces stack up and down. One window fills the screen, two split it. You never drag a window corner again, and you won't miss it.

**loka** is the shell, written in Rust: the bar, a dynamic island (yes, like the iPhone), the control centre, notifications, the tray and the clipboard history. One program, about 30 MB of RAM, and it sits under 1% CPU doing nothing, which is exactly what it should do.

**Settings** (Super+I) is an actual settings app with Wi-Fi, Bluetooth, sound, displays, keyboard, trackpad and friends. Every change is checked before it's applied, so a typo can't take the desktop down with it.

**evry** finds any file on the disk as you type. About 865,000 files, about 10 ms per search, and no background indexer chewing on your battery.

**[lekha](https://github.com/abhiram-naidu2007/lekha)** is my notes app: typing, handwriting, writing on PDFs, and turning handwriting into text in a few milliseconds. It has its own repo; the installer builds it.

**Worlds** are four complete looks that repaint every program at once:

| | |
|---|---|
| **Signal** | graphite and one red accent. Quiet, exact, the default |
| **Velvet** | deep indigo, gold and rose, with Telugu letterforms |
| **Prism** | steals its colours from whatever wallpaper you drop in |
| **Noir** | black, white, sharp corners and one seal-red accent |

Plus a cream **paper** mood for reading at night without burning your eyes.

**Sounds** are a tiny set, all in one musical key, and every sound means exactly one thing. Rising means yes, falling means no. Things happening *to* you call out, things *you* did answer back. Do Not Disturb mutes the first kind and never the second, because you should still hear yourself click.

Neovim, ghostty, bash, tmux, rofi and zathura all match, obviously.

## House rules

- **Nothing freezes.** When memory runs out, the biggest job gets killed, not the desktop.
- **"Fast" is a number.** Shell memory, search time, boot time and whether the NVIDIA card stayed asleep all get measured (`deskbench`). Vibes don't count.
- **Nothing unpinned.** Every download is checked against a hash, a commit or a version. Mismatch, and the install stops.
- **Tests never touch the real desktop.** They run in hidden displays with their own everything. I've broken enough things live, thanks.
- **Secrets stay secret.** Wi-Fi passwords never go through a command line, the clipboard history ignores password managers, and every commit gets scanned for keys before it's allowed to exist.

## Install

```sh
git clone https://github.com/abhiram-naidu2007/dotfiles ~/dotfiles && cd ~/dotfiles
./install.sh --dry-run all   # look before you leap
./install.sh all
```

Log out and pick **Niri** at the login screen. Run the installer again whenever you like; it doesn't mind. Anything of yours that's in the way is backed up to `~/.local/state/dotfiles/backup/` first. The top of `install.sh` lists every step if you only want one, like `./install.sh theme`.

## Keys worth knowing

Super is the Windows key (it has better things to do now). **Super+/** shows them all.

| Key | Does |
|---|---|
| Super+Space | Launcher: apps, files, web, calculator and windows (Ctrl+Tab to switch) |
| Super+O | Find any file |
| Super+A S D F G | Workspaces 1 to 5, right under your fingers |
| Super+X · N · I | Control centre · notifications · Settings |
| Super+C · Super+. | Clipboard history · emoji and symbols |
| Super+Shift+N · Super+Alt+N | Notes · a quick note from anywhere |
| PrtSc · Super+Shift+S | Screenshot everything · just an area |
| Super+Esc | Power menu |

Caps Lock is Esc when you tap it and Ctrl when you hold it, as nature intended. Holding Right Alt turns `h j k l` into arrow keys everywhere. On the trackpad, three fingers move between windows and workspaces, four open the overview, and swipes follow your fingers like on a Mac.

## Changing the look

```sh
rice world velvet          # signal, velvet, prism or noir
rice mode paper            # paper to read, night for normal
rice wall ~/Pictures/x.png # Prism recolours everything to match
```

Every open window changes at once. The colours come from `src/theme/templates/`. Edit those, never the generated files, or `rice` will overwrite your work and feel nothing.

## When something feels off

```sh
dots doctor   # what's broken, what crashed, which builds are older than their source
make check    # every linter plus the secret scan (also runs before each commit)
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
