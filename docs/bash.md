# bash, set up like fish
- Up arrow after typing "git" = history search for commands starting with git.
- `fish` starts fish with the same prompt, colours, short names and history: grey suggestions, `Right` accepts. `exit` goes back. Bash stays the default.
- Without the mouse: `Ctrl+Shift+K` / `J` scroll, `Ctrl+Shift+Up` / `Down` jump between commands, `Ctrl+Shift+F` search, `Ctrl+Shift+S` opens the whole scrollback in Neovim.
- Short names: `gs` is `git status`, `gd` is `git diff`, `gl` is a short log.
- Config: ~/.bashrc (linked from ~/dotfiles/home/bash). Machine-only lines (conda, cargo, private hosts): ~/.bashrc.local, not in git. Reload: `exec bash`.
- Colours follow `rice`: every open shell picks them up at its next prompt.

## Added tools
- `ev [words]`: every file on the disk, live, with a preview. Enter open, Alt+Enter cd there, Ctrl+O edit, Ctrl+Y copy path.
- `cd name`: a real folder, or else the best match of folders you have visited (zoxide). `cdi`: pick from a list. `z` / `zi` are the same.
- `t`: tmux session per project (sesh). `cheat words`: every key and command; `cheat -d git` a whole sheet, `cheat -p git` the PDF of it.
- Ctrl+P / Ctrl+N: history search for what you typed (same as Up / Down). Ctrl+L clears, Ctrl+D exits.
- Ctrl+R searches the history (atuin). Ctrl+T inserts a file, Alt+C goes into a folder (both fzf).
- Ctrl+X Ctrl+E edits the command line in Neovim.
- Selecting text in the terminal copies it. A command that ran longer than 10 s sends a notification if you are in another window when it ends.
- `ls` `ll` `lt` are eza (icons, git column, tree); `cat` is bat (syntax colours). Both use the terminal's palette.
- Typing a folder name alone cds into it (autocd). `**` matches any depth (globstar).
- `pokefetch`: system info beside a random Pokémon. `rice-greet`: the greeting again.
- `keymap`: the keyboard with every desktop shortcut on its key. `keymap file.png` saves it, `keymap --list` prints it.
- `pdf file.pdf`: zathura.

## The desktop from a terminal
- `rice world signal|noir|prism`, `rice mode night|paper`, `rice wall FILE`: the look. `rice help` lists the rest.
- `desk`: what the shortcuts call: screenshots, displays, windows, showcase.
- `ql FILE`: Quick Look. `glyph`: emoji and symbols. `plumb TEXT`: send text where it belongs.
- `power run CMD`: full speed while CMD runs. `power` says which profile is set and why.
- `hotspot on|off|qr`: share the internet over Wi-Fi.
- `jail --read FILE -- PROGRAM FILE`: open a file you do not trust, without network and without your other files.
- `appimg add FILE`: install an AppImage (`cheat -d apps`).
- `dots doctor`: what is broken. `dots undo HASH` reverts one commit, `dots check` and `dots e2e` run the tests.
