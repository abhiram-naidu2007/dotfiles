# Neovim: map of this config

Config: `~/dotfiles/home/nvim/.config/nvim` (linked to `~/.config/nvim`). Almost everything loads on first use.

**Lost?** Press `Space` and wait: a popup lists every key that can follow. `Space f k` searches all keys.
`F1` lists every Vim command, also while typing: search by what you want (`delete`, `select`, `replace`). `:Lazy` shows plugins, `:Mason` language servers, `:checkhealth` problems.

## Daily keys (`Space` = leader)
| Keys | What |
|---|---|
| `Space Space` | find a file in this project |
| `Space /` | search text in all files |
| `Space ,` or `Tab` / `Shift+Tab` | switch buffer |
| `Space e` or `Ctrl+N` | file tree. `-` opens the current folder as a buffer (rename = edit the name, `dd` deletes, `:w` applies) |
| `Space f e` | **Everything**: any file on the disk (same index as the desktop launcher; `pdf:` `notes/` work) |
| `Space f r` `f h` `f k` `f s` `f d` `f u` | recent files, help, key maps, symbols, problems, undo history |
| `Space f w` `f l` `f p` `f t` `f R` | word under the cursor, lines of this file, projects, TODO notes, the last picker again |
| `Space U` | undo tree |
| `Space w` / `Ctrl+S` | write |
| `Space b d` | close buffer. `Space b o` closes the others |
| `Space r` | **run this file** (python, rust, c, c++, lua, sh, js). `input.txt` beside it is fed in. In a `.typ` file: live PDF in zathura |
| `Ctrl+/` | terminal (again to hide). `Esc Esc` leaves terminal mode |
| `Space s v` `s h` `s x` `s e` | split right, split below, close split, equal sizes. `Ctrl+h j k l` or `Alt+h j k l` moves between splits; `Alt` also crosses into tmux panes |
| `s` + two characters | jump anywhere on screen (flash). `S` selects by syntax node |
| `gd` `grr` `K` `grn` `gra` | definition, references, docs, rename, code action |
| `gri` `gy` `gD` `gO` | implementations, type, declaration, outline of this file |
| `Space c s` `c R` `c i` `c o` `c h` `c l` | substitute the word under the cursor, rename the file, who calls this, what this calls, swap the argument with the previous / next |
| `Space R …` (Rust files) | `r` run a target or test, `d` debug one, `l` run the last again, `t` pick a test, `m` expand macro, `e` explain the error, `D` full compiler message, `c` open Cargo.toml. Clippy checks on every save. In `Cargo.toml`, `K` on a crate shows its versions |
| `Ctrl+Space` / `Backspace` | select the syntax node under the cursor; again grows it, Backspace shrinks it. Built in: `van`, `]n` `[n` |
| `Space c f` | format. Files format on save; `Space u f` turns that off and on |
| `Space S` | search and replace in all files, live preview (grug-far). In visual mode: the selection |
| `Space x x` `x X` `x s` `x r` | problems in the project, in this file, symbols outline, definitions and references (trouble). `]q` `[q` walk the open list |
| `Space c d` | explain the problem on this line. `]d` `[d` next / previous problem |
| `Space g g` | lazygit. `]h` `[h` next / previous change, `Space g h` show it, `Space g a` stage it, `Space g r` undo it, `Space g b` blame, `Space g v` diffview (`Space g q` closes it), `Space g H` history of this file, `Space g B` open on GitHub |
| `F9` `F5` `F10` `F11` `Shift+F11` `Shift+F5` | debugger, as in VS Code: breakpoint, start / continue, step over, step into, step out, stop. Same on `Space d b` `d c` `d o` `d i` `d O` `d t`. Python uses debugpy; C, C++ and Rust use gdb. In C / C++, `F5` offers "Build and debug this file" (`-g -O0`), "Debug a program" and "Attach" |
| `Space T t` `T f` `T a` `T l` `T d` | tests (pytest, cargo): nearest, this file, all, last again, debug nearest. `T s` test tree, `T o` output, `]t` `[t` next / previous failed test |
| `Space u …` | toggles: `w` wrap, `s` spelling, `d` diagnostics, `h` inlay hints, `z` zen, `a` animations |
| `Space q s` `q l` | restore the session of this folder / the last one |
| `Space ?` `Space l` `Space m` | keys of this buffer, plugins, language servers |

Completion: `Enter` accepts, `Tab` / `Shift+Tab` walk the list, `Ctrl+Space` opens it, `Ctrl+E` closes it.

## Commands and tricks (`F1`, `Space t`)
| Keys | What |
|---|---|
| `Space t t` | one trick to practise (also on the start screen) |
| `F1` or `Space t l` | every Vim command and nvim key, searchable by key or by what it does |
| `Super+/` then `vim` | the same list in rofi; `cheat vim` in a terminal. All three read `~/.local/share/rice/keys.tsv`: add your own there |
| `Space t k` | this file. `cheat -p nvim` in a terminal opens it as a PDF |
| `Space u k` | show the keys you press |

## Learning plan
One trick a day from `Space t t`; `nvim +Tutor` once a week until it feels slow.
Caps Lock: tap Esc, hold Ctrl (keyd, docs/keyboard.md). Write all code here, even when slow; the slow part is two to three weeks.
- Day 1: `nvim +Tutor`, twice.
- Week 1: rung 1 below. Week 2: rung 2. Week 3: rung 3 and 4. Week 4: rung 5 to 7. Then rung 8.
- A rung is done when the keys come without thinking; only then take the next.

## Ladder
Work one rung at a time; a rung is done when you use it without thinking.
1. **Words, not characters**: `w b e`, `0 ^ $`, `f t ; ,`, counts (`3w`, `5j`: relative numbers are in the margin).
2. **Verb + noun**: `d c y` with `iw i" i( ip`, and `a` versions. `ciw`, `ci"`, `dap`, `yip`. Then `.` to repeat.
3. **Search is a motion**: `/word`, `*`, `n`; `d/word`, `cgn` + `.`. `s` + two characters for anything on screen.
4. **Structure**: `daf` `cia` `vif` (function, argument), `Ctrl+Space` to grow a selection, `]f [f`, `gS`, `ysiw"` `cs"'` `ds"`.
5. **Registers and macros**: `"0p`, `"ay`, `Ctrl+R` in insert; `qa … q`, `@a`, `:'<,'>normal @a`.
6. **The command line**: `:%s/old/new/gc` (live preview), `:g/pat/d`, `:g/pat/normal …`, `:'<,'>!sort`, `q:`.
7. **Lists**: `Space /` then `Ctrl+Q` sends hits to quickfix; `:cdo s/a/b/ | update` changes them all.
8. **Jumps and marks**: `Ctrl+O` `Ctrl+I`, `g;`, `gi`, `ma` `'a`, `Ctrl+^`.

## Layout
| File | What |
|---|---|
| `init.lua` | entry: loads the four `config` files |
| `lua/config/options.lua` `keymaps.lua` `autocmds.lua` `lazy.lua` | settings, keys without a plugin, automatic behaviour, plugin manager |
| `lua/plugins/ui.lua` | snacks (start screen, pickers, tree, notifications, terminal), which-key, lualine, icons, smear cursor, markdown, drop |
| `lua/plugins/editor.lua` | mini (text objects, surround, pairs, move, split/join), flash, oil, gitsigns, sessions, tmux navigation |
| `lua/plugins/coding.lua` | treesitter, completion (blink), formatting (conform) |
| `lua/plugins/lsp.lua` | language servers: lua, python (ty + ruff), c/c++ (clangd), typst, bash |
| `lua/plugins/lang.lua` | Rust: rustaceanvim (rust-analyzer from rustup, clippy), crates.nvim |
| `lua/plugins/tools.lua` | debugger (debugpy, gdb, rust-gdb), tests (neotest) |
| `lua/rice/` | own code: `run.lua` `evry.lua` `tricks.lua` `typst.lua` |
| `colors/rice.lua`, `lua/lualine/themes/rice.lua` | generated from the desktop palette by `rice`; follow the world and night / paper live |

Add a plugin: a new table in one of `lua/plugins/*.lua`, with the key, command or event that should load it.
