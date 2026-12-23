<div align="center">

<img src="assets/wallpaper/signal/signal.png" alt="Signal world wallpaper" width="100%">

# dotfiles

The setup on my laptop: Ubuntu 26.04 with the niri window manager, plus the programs I wrote around it.

</div>

I wanted my desktop to feel as smooth as a Mac without giving up the speed of a bare Linux setup. Most of what's here started as a small fix for something that annoyed me and then grew, the way these things do. It's built for my machine and my habits, so please don't install all of it blind. Take whatever is useful, and if something breaks, it probably broke for me first.

## What's in it

niri arranges windows in columns that scroll sideways, with workspaces stacked above and below. A single window fills the screen, and opening a second one splits it in half. I don't miss dragging window corners around.

loka is the bar at the top, written in Rust. The same program also runs the notification popups, the control centre, the tray, the clipboard history and a small "dynamic island" in the middle that shows the time, music and recordings. It uses about 30 MB of memory and close to no CPU when nothing is happening.

Settings (Super+,) covers Wi-Fi, Bluetooth, sound (a full mixer, up to 150 %), displays, windows, keyboard, trackpad, default and startup apps, printers and updates. It checks every niri change with `niri validate` before applying it, so a mistake can't break the session.

evry finds files by name as you type. It searches my whole disk, about 865,000 files, in roughly 10 ms per query, and it doesn't keep anything running in the background.

[lekha](https://github.com/abhiram-naidu2007/lekha) is my notes app for typing and handwriting. It lives in its own repository; the installer builds it.

The look comes in three Swiss/Braun monochrome "worlds" that recolour every program at once — pure black or deep obsidian charcoal, `2px` window borders that shade from the first accent to the second, `10px` corners, blurred glass behind windows, zero shadows, `Inter` + `JetBrainsMono Nerd Font` only. **Signal** is Braun obsidian charcoal with one surgical red accent (the default). **Noir** is pure OLED black with sharp `0px` corners and Nothing red for errors. **Prism** pulls its accent hues from your wallpaper with the same shapes as Signal. There's also an archival cream **paper** mode for reading.

There's a small set of sounds too, all in one musical key, where each sound means one thing: a rising sound for yes or on, a falling one for no or off. Do Not Disturb silences notifications but still lets you hear your own actions.

Neovim, ghostty, bash, fish, tmux, rofi and zathura are set up to match.

## Install

```sh
git clone https://github.com/abhiram-naidu2007/dotfiles ~/dotfiles && cd ~/dotfiles
./install.sh --dry-run all   # shows what would happen without changing anything
./install.sh all
```

Then log out and choose Niri on the login screen. The installer is safe to run again. If one of your own files is in the way, it gets moved to `~/.local/state/dotfiles/backup/` first. Downloads are pinned to a hash, commit or version, and the install stops if one doesn't match. The comment at the top of `install.sh` lists the individual steps, such as `./install.sh theme`.

## Keys

Super is the Windows key. Super+/ searches every shortcut, and Super+Shift+/ shows them on a picture of the keyboard. That picture is drawn from the real config, so it can't go out of date the way my notes do.

<img src="docs/keyboard.png" alt="Keyboard with every shortcut on its key" width="100%">

The right hand does most of the work: `j` and `k` step through windows and workspaces, `h` and `l` go sideways.

| Key | What it does |
|---|---|
| Super+Space | Launcher for apps, files, the web, a calculator and open windows |
| Super+O | Find a file |
| Super+1 to 0 | Workspaces (Shift takes the window there with you, Ctrl sends it and you stay) |
| Super+U, Super+; | Back to the last workspace, drop-down terminal |
| Super+I, N, Comma | Control centre, notifications, Settings |
| Super+C, Super+. | Clipboard history, emoji and symbols |
| Super+Shift+N, Super+Ctrl+N | Notes, or a quick note from anywhere |
| PrtSc, Super+S | Screenshot of the screen, or of an area |
| Super+Shift+W | World & wallpaper card picker (`Tab`/`j`/`k` world, `h`/`l` wall, `Enter` apply, `Esc` close) |
| Super+Shift+T | Toggle Night / Paper mode |
| Super+G | Showcase: system monitor, a Pokémon, clock and calendar |
| Super+Esc | Power menu |

Caps Lock works as Esc when tapped and Ctrl when held. Holding Right Alt turns `h j k l` into arrow keys in every program. On the trackpad, three fingers move between windows and workspaces and four fingers open the overview.

## Changing the look

```sh
rice world signal            # or noir, prism
rice mode paper              # archival cream for reading, night for dark
rice wall ~/Pictures/x.png   # set a wallpaper; Prism recolours to match it
```

Open windows update straight away. The colours are generated from `src/theme/templates/`, so change those rather than the generated files, which get overwritten.

## Adding apps

Anything from apt, snap or a `.deb` shows up in the launcher by itself. An AppImage doesn't: it's just a file until something registers it, so I wrote `appimg` for that.

```sh
appimg add ~/Downloads/App.AppImage   # command, icon and launcher entry; again with a newer file to update
appimg list
appimg remove app
```

It checks the download against a SHA-256 if you give it one, and unpacks it without network or access to your files. More in [docs/apps.md](docs/apps.md).

## When something breaks

```sh
dots doctor   # failing checks, crashed services, builds older than their source
make check    # linters and a secret scan; this also runs before every commit
make e2e      # presses real keys in a hidden Neovim and a hidden niri
```

The tests run on their own hidden displays, so they never touch the desktop you're using.

## A few rules I stick to

If memory runs out, the biggest program gets stopped instead of the whole desktop freezing. Wi-Fi passwords are never passed on a command line, and the clipboard history skips anything copied from a password manager. Files I don't trust are opened inside `jail`, which only lets a program see the files you name and gives it no network.

## Layout

```
home/     config files, linked into ~
src/      the programs: loka, evry, theme, art, limusic, thorium
system/   the few files that go under /etc
assets/   wallpapers, one folder per world
docs/     cheat sheets for the keyboard, Neovim, git, bash and installing apps (PDF versions in docs/typst)
tests/    the hidden Neovim, niri and shortcut tests
```

## Thanks

None of this would exist without other people's work. niri is the reason the desktop feels the way it does. Some scripts in `src/loka/scripts/` started in Panacea (MIT licence, see `src/loka/LICENSE-panacea`). The trackpad swipes follow niri's gestures and Apple's WWDC talk *Designing Fluid Interfaces*.
