#import "template.typ": *

#let accent = rgb("#b45309")

#show: cheatsheet.with(
  title: "Bash & Shell Tools",
  subtitle: "Fish-like ergonomics · fzf · zoxide · eza · bat",
  badge: "~/.bashrc",
  accent: accent,
  cols: 1,
)

#columns(2, gutter: 7pt)[

#card(title: "Fish-Like Ergonomics", tag: "interactive", accent: accent)[
  #kv((
    ([#k("Up") / #k("Down")], [History prefix search — type `git` then #k("Up") for commands starting with `git`]),
    ([#cmd("gs") #cmd("gd") #cmd("gl") #cmd("gc")], [`git status`, `git diff`, short log, `git commit`]),
    ([#cmd("fish")], [Fish with the same look and names; grey suggestions, #k("Right") accepts, `exit` goes back]),
    ([#k("Ctrl+Shift+K") / #k("J")], [Scroll the terminal (`Ctrl+Shift+F` search, `Ctrl+Shift+S` scrollback in Neovim)]),
    ([#k("Ctrl+P") / #k("Ctrl+N")], [History prefix search (same as #k("Up") / #k("Down"))]),
    ([#k("Ctrl+L") / #k("Ctrl+D")], [Clear screen / Exit shell]),
    ([#k("Ctrl+X") #k("Ctrl+E")], [Edit the command line in Neovim]),
    ([#k("Ctrl+Shift+N T O E")], [New window, tab, split right, split below]),
    ([#k("Ctrl+Shift+Up") / #k("Down")], [Previous / next command in the scrollback]),
  ))
  #v(3pt)
  #tip(accent: accent)[
    *Autocd & Globstar:* Type a folder name alone to `cd` into it. `**` matches any directory depth.
  ]
]

#card(title: "Fuzzy Navigation & History", tag: "shortcuts", accent: accent)[
  #kv((
    ([#k("Ctrl+R")], [Search the whole command history (`atuin`)]),
    ([#k("Ctrl+T")], [Insert a file path at the cursor (`fzf`)]),
    ([#k("Alt+C")], [`cd` into a subfolder (`fzf`)]),
    ([#cmd("cd name")], [Real folder, or best match of visited folders (`zoxide`); `z` is identical]),
    ([#cmd("cdi") / #cmd("zi")], [Pick a visited folder from an interactive list]),
    ([#cmd("cd -")], [Jump back to the previous folder]),
  ))
]

#card(title: "The Desktop from a Terminal", tag: "own tools", accent: accent)[
  #kv((
    ([#cmd("rice world noir")], [Switch world (`signal` `noir` `prism`); #cmd("rice mode paper") for reading]),
    ([#cmd("ql FILE")], [Quick Look: pictures, PDFs, video, audio, code, folders]),
    ([#cmd("power run CMD")], [Full speed while `CMD` runs; #cmd("power") says what is set and why]),
    ([#cmd("hotspot on")], [Share the internet over Wi-Fi (`off`, `qr`)]),
    ([#cmd("jail --read F -- PROG F")], [Open an untrusted file: no network, no other files]),
    ([#cmd("appimg add FILE")], [Install an AppImage (`list`, `remove NAME`)]),
    ([#cmd("dots doctor")], [What is broken; #cmd("dots undo HASH") reverts one commit]),
  ))
]

#colbreak()

#card(title: "Every File on Disk (ev)", tag: "evry", accent: accent)[
  #cmd("ev [words]") — live fuzzy search across every file on disk with a preview pane.
  #v(3pt)
  #kv((
    ([#k("Enter")], [Open file in its default app]),
    ([#k("Alt+Enter")], [`cd` into the file's directory]),
    ([#k("Ctrl+O")], [Open in `$EDITOR` (Neovim)]),
    ([#k("Ctrl+Y")], [Copy full path to clipboard]),
  ))
]

#card(title: "Modern Replacements & Session Tools", tag: "daily", accent: accent)[
  #kv((
    ([#cmd("t")], [Open or attach a `tmux` session per project (`sesh` + `zoxide`)]),
    ([#cmd("cheat words")], [Search every keybind and command (same list as #k("Super+/"))]),
    ([#cmd("cheat -d sheet")], [Read a full doc sheet (`git`, `keyboard`, `nvim`, `bash`); #cmd("cheat -p sheet") opens the PDF]),
    ([#cmd("keymap")], [Picture of the keyboard with every desktop shortcut]),
    ([#cmd("ls") / #cmd("ll") / #cmd("lt")], [`eza` — icons, git status column, and tree view]),
    ([#cmd("cat file")], [`bat` — syntax-highlighted pager using terminal palette]),
    ([#cmd("pdf file.pdf")], [Open PDF in `zathura`]),
    ([#cmd("pokefetch") / #cmd("rice-greet")], [System info beside a random Pokémon / replay greeting]),
  ))
]

#card(title: "Config & Reloading", tag: "~/dotfiles/home/bash", accent: accent)[
  - *Tracked config:* `~/dotfiles/home/bash/.bashrc` (linked to `~/.bashrc`), and `~/.inputrc`.
  - *Machine-local overrides:* `~/.bashrc.local` (conda, cargo, private hosts — not in git).
  - *Live theme:* Colours follow `rice`; every open shell picks up palette changes at its next prompt.
  - *Reload:* #cmd("exec bash")
]
] // end Page 1 columns

#pagebreak()

#section-banner("Visual Aids & Fluid Zero-Mouse Terminal Flow", subtitle: "Minimal keystrokes · fuzzy everything · instant context switching", accent: accent)
#v(4pt)

#card(title: "Visual Map: Keystroke-Saving Pipeline", tag: "speed", accent: accent)[
  #align(center)[
    #grid(
      columns: (1fr, auto, 1fr, auto, 1fr, auto, 1fr),
      gutter: 5pt,
      align: center + horizon,
      node("Jump Folder", sub: "cd dot  (zoxide)", accent: accent),
      arrow(accent: accent),
      node("Open Session", sub: "t  (sesh + tmux)", accent: rgb("#0f766e")),
      arrow(accent: accent),
      node("Find Any File", sub: "ev foo  (evry)", accent: rgb("#4338ca")),
      arrow(accent: accent),
      node("Edit / Run", sub: "Ctrl+O → Space+r", accent: rgb("#15803d")),
    )
  ]
]

#v(2pt)

#columns(2, gutter: 8pt)[
  #card(title: "Visual Map: Typing Less", tag: "typing less", accent: accent)[
    #kv((
      ([Type `git` + #k("Up")], [Walks *only* past `git ...` commands]),
      ([#cmd("gs") + #k("Enter")], [Runs `git status`]),
      ([#k("Ctrl+R")], [Fuzzy-pick any past command across all sessions]),
      ([#k("Ctrl+T") / #k("Alt+C")], [Insert any file path at cursor / fuzzy `cd` into subfolder]),
    ))
  ]
  #colbreak()
  #card(title: "Fluid Zero-Mouse Combos", tag: "daily habits", accent: accent)[
    - *Never type `cd ../../..`:* Type #cmd("cd part-of-name") from anywhere, or #cmd("cd -") to flip back.
    - *Never type `clear` or `exit`:* #k("Ctrl+L") clears, #k("Ctrl+D") exits.
    - *Find & jump in one motion:* #cmd("ev report") → #k("Alt+Enter") drops your shell straight into that folder; #k("Ctrl+Y") copies its path.
    - *Forgot a key?* #cmd("cheat tmux") or #cmd("cheat -d nvim") without leaving the terminal.
  ]
]
