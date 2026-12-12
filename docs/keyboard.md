# Keyboard: one rule for every program

`h j k l` always means left, down, up, right. The modifier says how far the move reaches:

| Hold | h j k l moves | Where |
|---|---|---|
| `Super` | between windows (`Shift`: the window itself, `Ctrl`: workspaces). Left hand `a s d f g` = workspaces 1-5 | niri |
| `Alt` | between Neovim splits and tmux panes, as one grid | tmux + Neovim |
| `Right Alt` | the text cursor: arrows | every program (keyd) |

The mouse still works everywhere: click to focus, drag borders, wheel scrolls in tmux, `Super` + drag moves a floating window.

## Caps Lock and the Right Alt layer (keyd, below the compositor)
Config: `~/dotfiles/system/keyd/default.conf`, installed to `/etc/keyd/default.conf`.

- **Caps Lock**: tap = `Esc`, hold = `Ctrl`. The corner `Ctrl` key still works.
- **Right Alt held** (right thumb), right hand: `h j k l` arrows, `u` / `o` Home / End, `i` / `,` Page Up / Page Down, `Backspace` Delete.
- **Right Alt held**, left hand: `s` / `d` volume down / up, `a` / `f` previous / next track, `Space` play-pause, `z` mute, `x` / `c` brightness down / up.
- `Shift` or `Ctrl` with the layer selects or jumps by word, as with real arrows.
- Stuck keyboard: press `Backspace` + `Esc` + `Enter` together to stop keyd. After editing the config: `sudo install -m644 ~/dotfiles/system/keyd/default.conf /etc/keyd/default.conf && sudo systemctl restart keyd` (Ubuntu names the program `keyd.rvaiya`).

## Desktop keys (Super+/ lists all)
| Key | Does |
|---|---|
| `Super+A S D F G` | workspaces 1-5 on the home row (`Super+1..0` still work). Pressing the one you are on goes back |
| `Super+Caps+A..G` | take the column to workspace 1-5 and follow it (Caps held = Ctrl). `Super+Shift+1..0` sends it without following |
| `Super+Tab` | back to the previous workspace |
| `Super+Ctrl+H` / `L` | previous / next workspace. `Super+Ctrl+K` overview, `Super+Ctrl+J` show the desktop |
| `Super+Ctrl+Shift+H` / `L` | move the workspace to the left / right monitor |
| `Super+Shift+F` / `Super+Shift+M` | fullscreen / maximise the column |
| `Super+T` | the column as tabs, or split again |
| `Super+[` / `Super+]` | put the window into the column on its left / right (`Super+Shift+V` takes it out) |
| `Super+Alt+H J K L` | resize directly, no mode. `Super+Alt+R` cycles preset widths, `Super+Alt+C` centres |
| `Super+Shift+Space` | float / tile the window. `Super+Alt+Space` moves focus between floating and tiled |
| `Super+W` or `Super+'` | every open window in a list: type to filter, Enter goes there |
| `Super+Space` / `Super+O` / `Super+Shift+O` | launcher / find files / PDFs, newest first |
| `Super+B` | go to Thorium if it is open, else open it. `Super+Alt+B` new window, `Super+Shift+B` profile |
| `Super+N` / `Super+X` / `Super+Y` / `Super+C` | notifications / control centre / calendar / clipboard history |
| `Super+I` or `Super+,` | Settings |
| `Super+Shift+T`, then a letter | look: `t` worlds, `n` next world, `a` math art, `w` showcase, `k` kaomoji |
| `Super+P` | display layout menu (mirror, extend, one screen) |
| `Super+Print` / `Super+Ctrl+R` / `Super+Shift+S` | capture menu / start or stop recording / screenshot |
| `Super+Shift+Esc` / `Super+Esc` | lock / power menu |
| `Super+R` | hints in the browser: letters on every link, button and field |
| `Super+Shift+P` / `Super+Ctrl+P` | colour picker / power profile |
| `Super+Alt+F` | focus: 25 quiet minutes, a chime at the end |
| `Super+.` | emoji, symbols, kaomoji and snippets |
| `Super+Shift+Enter` | the selected text goes where it belongs (`Super+Ctrl+Enter` lists every choice) |
| `Super+Shift+E` | quit niri (log out) |

## tmux (prefix `Alt+Space`)
Config: `~/dotfiles/home/tmux/.config/tmux/tmux.conf`. Start with `t` in any terminal.

- `t`: fuzzy list of running sessions and the folders you use (sesh + zoxide). Enter opens or attaches.
- `Alt+h j k l`: move between panes and Neovim splits.
- prefix `|` `-` split, `c` new window, `Tab` last window, `z` zoom, `x` close, `d` detach.
- `Alt+S` (or prefix `s`) sessions popup, `S` tree, `L` last session, `v` copy mode (`v` select, `y` copy), `r` reload.

## Speed habits, in order
1. Caps Lock for every `Ctrl`. Never the corner key.
2. `Ctrl+L` instead of `clear`, `Ctrl+D` instead of `exit`, `Ctrl+P` for the last command that starts with what you typed.
3. `cd part-of-name` jumps anywhere you have been. `cd -` goes back.
4. One tmux session per project (`t`), Neovim in one pane, a shell in another, `Alt+h/l` between them.
5. `Super+A S D F G` jump to workspaces 1-5 without leaving the home row; `Super+B`, `Super+Z`, `Super+M` bring the app forward; `Super+Tab` flips between your two workspaces; `Super+W` finds any window by name.
6. Anything you do twice a day and have no key for: add it to `keys.tsv` or the niri config, never memorise a mouse path.

Search everything: `Super+/` on the desktop, `cheat WORDS` in a terminal, `cheat -d git` for a whole sheet.
