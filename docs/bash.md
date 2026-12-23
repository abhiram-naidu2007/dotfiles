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
- `t`: tmux session per project (sesh). `cheat words`: every key and command; `cheat -d git` a whole sheet.
- Ctrl+P / Ctrl+N: history search for what you typed (same as Up / Down). Ctrl+L clears, Ctrl+D exits.
- Ctrl+R history search, Ctrl+T insert a file, Alt+C cd into a folder (fzf).
- `ls` `ll` `lt` are eza (icons, git column, tree); `cat` is bat (syntax colours). Both use the terminal's palette.
- Typing a folder name alone cds into it (autocd). `**` matches any depth (globstar).
- `pokefetch`: system info beside a random Pokémon. `rice-greet`: the greeting again, with two shortcuts to learn today.
- `keymap`: the keyboard with every desktop shortcut on its key. `keymap file.png` saves it, `keymap --list` prints it.
- `pdf file.pdf`: zathura.
