# Keyboard: one rule for every program

`h j k l` always means left, down, up, right. The modifier says how far the move reaches:

| Hold | h j k l moves | Where |
|---|---|---|
| `Super` | between windows. `j k` go on into the next workspace (they stack downwards), `h l` along the columns. `Shift`: the window itself. `Ctrl`: whole workspaces (`j k`) and monitors (`h l`) | niri |
| `Alt` | between Neovim splits and tmux panes, as one grid | tmux + Neovim |
| `Right Alt` | the text cursor: arrows | every program (keyd) |

The mouse still works everywhere: click to focus, drag borders, wheel scrolls in tmux, `Super` + drag moves a floating window.

## Caps Lock and the Right Alt layer (keyd, below the compositor)
Config: `~/dotfiles/system/keyd/default.conf`, installed to `/etc/keyd/default.conf`.

- **Caps Lock**: tap = `Esc`, hold = `Ctrl`. The corner `Ctrl` key still works.
- **Right Alt held** (right thumb — use **Left Alt** for `Alt+*` app/tmux/nvim shortcuts), right hand: `h j k l` arrows, `u` / `o` Home / End, `i` / `,` Page Up / Page Down, `Backspace` Delete.
- **Right Alt held**, left hand: `s` / `d` volume down / up, `a` / `f` previous / next track, `Space` play-pause, `z` mute, `x` / `c` brightness down / up.
- `Shift` or `Ctrl` with the layer selects or jumps by word, as with real arrows.
- Stuck keyboard: press `Backspace` + `Esc` + `Enter` together to stop keyd. After editing the config: `sudo install -m644 ~/dotfiles/system/keyd/default.conf /etc/keyd/default.conf && sudo systemctl restart keyd` (the service is `keyd`; the binary is `/usr/bin/keyd.rvaiya`).

## Desktop keys (Super+/ lists all)
![Every shortcut on its key](keyboard.png)

`Super+Shift+/` shows this picture full screen, drawn from the real config in the colours of the current world.
One grammar: `Super`+key opens or does it. `Shift` moves it or gives the other version. `Ctrl` reaches further: workspaces, monitors, the system. `Alt` changes size and layout.

| Key | Does |
|---|---|
| `Super+1..0` | workspace n. Pressing the one you are on goes back |
| `Super+Shift+1..0` / `Super+Ctrl+1..0` | move the column to workspace n and follow / send it silently and stay |
| `Alt+Tab` / `Alt+\`` | recent windows / same-app windows (hold Alt) |
| `Super+U` (or `Super+Tab`) / `Super+Shift+Tab` | last workspace, there and back / overview |
| `Super+Ctrl+J` / `K` | next / previous workspace (`Shift`: move the workspace itself) |
| `Super+Ctrl+H` / `L` | left / right monitor (`Shift`: move the workspace there) |
| `Super+Wheel` / `Super+Shift+Wheel` | scroll workspaces/columns / move column left-right |
| `Super+Return` / `Super+Q` / `Super+;` (or `` Super+` ``) | terminal (ghostty) / close window / drop-down terminal |
| `Super+E` / `Super+A` / `Super+V` | go to Files (Thunar) / Claude / VS Code if open, else open it. Again: its next window. `Super+Shift+E`: a new Files window |
| `Super+M` / `Super+Z` | music (limusic) / WhatsApp (zapfast) |
| `Super+G` | showcase: system monitor, a Pokémon, clock and calendar on an empty workspace. Again closes it |
| `Super+D` / `Super+Shift+D` | show the desktop / Do Not Disturb |
| `Super+F` / `Super+Shift+F` / `Super+Ctrl+F` | maximise the column / fullscreen / widen it into the free space |
| `Super+T` | the column as tabs, or split again |
| `Super+[` / `Super+]` | put the window into the column on its left / right |
| `Super+Alt+H J K L` | resize. `Super+Alt+R` preset widths, `Super+Alt+C` centre |
| `Super+Shift+Space` | float / tile the window. `Super+Alt+Space` moves focus between floating and tiled |
| `Super+Shift+O` | pin: the window floats and follows you to every workspace. Again lets it go |
| `Super+W` | every open window in a list: type to filter, Enter goes there |
| `Super+Space` / `Super+O` | launcher / find files |
| `Super+B` | go to Thorium if it is open, else open it. Again: its next window. `Super+Shift+B` profile |
| `Super+N` / `Super+I` / `Super+Y` / `Super+C` | notifications / control centre / calendar / clipboard history. Inside: arrows or `h j k l` move, `Enter` presses, `Esc` goes back |
| `Super+Shift+N` / `Super+Ctrl+N` | notes (lekha) / a quick note from anywhere |
| `Super+,` | Settings (with more than one keyboard layout set there, `Super+Ctrl+Space` switches between them) |
| `Super+Shift+W` | wallpaper and world cards picker (`loka`): `Tab`/`Shift+Tab`/`j`/`k` world, `h`/`l`/`←`/`→`/swipe wall, `Enter` apply, `Esc`/right-click close |
| `Super+Shift+T` | toggle Night / Paper mode (`rice mode next`) |
| `Super+Alt+Esc` | toggle keyboard shortcut inhibit (games / VMs) |
| `Super+P` / `Super+Ctrl+P` | display layout menu / power profile |
| `Super+S` / `Super+Shift+S` / `Super+Ctrl+R` | screenshot (area, window or screen) / screenshot and draw on it / start or stop recording |
| `Super+Ctrl+S` / `Super+Ctrl+Z` | read the text in a dragged area onto the clipboard (tesseract, English) / freeze the screen and zoom in |
| `Print` / `Alt+Print` / `Super+Print` | whole screen / focused window / capture menu |
| `Super+Shift+Esc` / `Super+Esc` | lock / power menu |
| `Super+R` | click by keyboard: type the two letters of a spot (in the browser: letters on every link, button and field) |
| `Super+Shift+R` | exact spot: two letters, then narrow down; `g` left, `h` right, `b` middle click |
| `Super+Shift+P` | colour picker |
| `Super+Shift+Y` | focus: 25 quiet minutes, a chime at the end |
| `Super+.` | emoji, symbols, kaomoji and snippets |
| `Super+Shift+Enter` | the selected text goes where it belongs |
| `Super+/` / `Super+Shift+/` | search every key and command (rofi) / picture of the keyboard |

## tmux (prefix `Alt+Space`)
Config: `~/dotfiles/home/tmux/.config/tmux/tmux.conf`. Start with `t` in any terminal.

- `t`: fuzzy list of running sessions and the folders you use (sesh + zoxide). Enter opens or attaches.
- `Alt+h j k l`: move between panes and Neovim splits.
- prefix `|` `-` split, `c` new window, `Tab` last window, `z` zoom, `x` close, `d` detach.
- prefix `h j k l` moves between panes, `H J K L` resizes, `1..9` goes to that window.
- prefix `s` sessions popup, `S` tree, `L` last session, `g` lazygit popup, `v` copy mode (`v` select, `y` copy), `r` reload. (`Alt+S` was unbound so it never steals TUIs.)

## Speed habits, in order
1. Caps Lock for every `Ctrl`. Never the corner key.
2. `Ctrl+L` instead of `clear`, `Ctrl+D` instead of `exit`, `Ctrl+P` for the last command that starts with what you typed.
3. `cd part-of-name` jumps anywhere you have been. `cd -` goes back.
4. One tmux session per project (`t`), Neovim in one pane, a shell in another, `Alt+h/l` between them.
5. `Super+1..5` for workspaces; `Super+B`, `E`, `A`, `V`, `Z`, `M` bring the app forward; `Super+Tab` flips between your two workspaces; `Super+W` finds any window by name.
6. Anything you do twice a day and have no key for: add it to `keys.tsv` or the niri config, never memorise a mouse path.

Search everything: `Super+/` on the desktop, `cheat WORDS` in a terminal, `cheat -d git` for a whole sheet, `cheat -p keyboard` for a PDF.
