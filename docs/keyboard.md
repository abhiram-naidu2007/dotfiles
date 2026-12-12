# Keyboard: one rule for every program

`h j k l` always means left, down, up, right. The modifier says how far the move reaches:

| Hold | h j k l moves | Where |
|---|---|---|
| `Super` | between windows (`Shift`: the window itself, `Ctrl`: workspaces). Left hand `a s d f g` = workspaces 1-5 | niri |
| `Alt` | between Neovim splits and tmux panes, as one grid | tmux + Neovim |
| `Right Alt` | the text cursor: arrows | every program (keyd) |

The mouse still works everywhere: click to focus, drag borders, wheel scrolls in tmux, `Super` + drag moves a floating window.

## Caps Lock and the Right Alt layer (keyd, below X)
Config: `~/dotfiles/system/keyd/default.conf`, installed to `/etc/keyd/default.conf`.

- **Caps Lock**: tap = `Esc`, hold = `Ctrl`. The corner `Ctrl` key still works.
- **Right Alt held** (right thumb), right hand: `h j k l` arrows, `u` / `o` Home / End, `i` / `,` Page Up / Page Down, `Backspace` Delete.
- **Right Alt held**, left hand: `s` / `d` volume down / up, `a` / `f` previous / next track, `Space` play-pause, `z` mute, `x` / `c` brightness down / up.
- `Shift` or `Ctrl` with the layer selects or jumps by word, as with real arrows.
- Stuck keyboard: press `Backspace` + `Esc` + `Enter` together to stop keyd. After editing the config: `sudo install -m644 ~/dotfiles/system/keyd/default.conf /etc/keyd/default.conf && sudo systemctl restart keyd` (Ubuntu names the program `keyd.rvaiya`).

## Desktop keys that changed (Super+/ lists all)
| Key | Now |
|---|---|
| `Super+A S D F G` | workspaces 1-5 on the home row (`Super+1..0` still work). Pressing the one you are on goes back |
| `Super+Caps+A..G` | take the window to workspace 1-5 and follow it (Caps held = Ctrl) |
| `Super+Shift+F` | fullscreen (was `Super+F`) |
| `Super+Shift+O` | PDFs, newest first (was `Super+D`) |
| `Super+PrtSc` | capture menu (was `Super+Ctrl+S`) |
| `Super+B` | go to Thorium if it is open, else open it. `Super+Alt+B` new window, `Super+Shift+B` profile |
| `Super+Tab` | back to the previous workspace (the number of the one you are on does the same). `Super+Shift+Tab` takes the window along |
| `Super+W` | window switcher (was `Super+Tab`) |
| `Super+T` | layout: tabs, side by side, stacked, one key cycles (was `Super+S`) |
| `Super+Alt+H J K L` | resize directly, no mode (was `Super+R`) |
| `Super+[` / `Super+]` | select the parent frame / back inside |
| `Super+Ctrl+Shift+H` / `L` | move the workspace to the left / right monitor |
| `Super+Ctrl+H` / `L` | previous / next workspace |
| `Super+Shift+G` | go to the window asking for attention (was `Super+G`) |
| `Super+;` / `Super+Shift+;` | show parked windows / park this one (scratchpad, right pinky; was `Super+A`). The launcher is only `Super+Space` |
| `Super+N` | notifications (was `Super+Shift+N`) |
| `Super+Shift+T`, then a letter | look and fun: `t` worlds, `n` next world, `a` math art, `l` live on/off, `s` next scene, `w` showcase, `c` desktop cat, `k` kaomoji |
| `Super+P`, then a letter | displays: `m` mirror, `e` extend, `o` monitor only, `l` laptop only, `p` menu |
| `Super+Shift+Esc` | lock (was `Super+G`, on the home row) |
| `Super+R` | hints: letters on every link, button and field in the browser; elsewhere the keyboard pointer |
| `Super+'` | a letter on every window and tab: type it to go there |
| `Super+Shift+P` / `Super+Ctrl+P` | colour picker / power profile |
| `Super+Alt+F` | focus: 25 quiet minutes, a chime at the end |
| `Super+.` | emoji, symbols, kaomoji and snippets |
| `Super+Shift+Enter` | the selected text goes where it belongs (`Super+Ctrl+Enter` lists every choice) |
| removed | `Super+F5 F6 F8-F12` (Right Alt layer), `Super+KP_Enter`, `Super+Shift+E` (`Super+Esc`), `Super+,` (gear in the control centre), `Super+-` |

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
5. `Super+A S D F G` jump to workspaces 1-5 without leaving the home row; `Super+B`, `Super+Z`, `Super+M` bring the app forward; `Super+Tab` flips between your two workspaces; `Super+W` finds any window by name, `Super+'` any window by one letter.
6. Anything you do twice a day and have no key for: add it to `keys.tsv` or the niri config, never memorise a mouse path.

Search everything: `Super+/` on the desktop, `cheat WORDS` in a terminal, `cheat -d git` for a whole sheet.
