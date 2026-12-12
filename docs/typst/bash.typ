#import "template.typ": *

#let accent = rgb("#b45309")

#show: cheatsheet.with(
  title: "Bash & Shell Tools",
  subtitle: "Fish-like ergonomics · ble.sh · fzf · zoxide · eza · bat",
  badge: "~/.bashrc",
  accent: accent,
  cols: 1,
)

#columns(2, gutter: 7pt)[

#card(title: "Fish-Like Ergonomics (ble.sh)", tag: "interactive", accent: accent)[
  #kv((
    ([#k("Up") / #k("Down")], [History prefix search — type `git` then #k("Up") for commands starting with `git`]),
    ([#k("Right")], [Accept grey autosuggestion]),
    ([#k("Alt+F")], [Accept one word of autosuggestion]),
    ([#cmd("gs") + #k("Space")], [Abbreviations expand on space (`gs` → `git status`); plain aliases without ble.sh]),
    ([#k("Ctrl+P") / #k("Ctrl+N")], [History prefix search (same as #k("Up") / #k("Down"))]),
    ([#k("Ctrl+L") / #k("Ctrl+D")], [Clear screen / Exit shell]),
  ))
  #v(3pt)
  #tip(accent: accent)[
    *Autocd & Globstar:* Type a folder name alone to `cd` into it. `**` matches any directory depth.
  ]
]

#card(title: "Fuzzy Navigation & History (fzf)", tag: "shortcuts", accent: accent)[
  #kv((
    ([#k("Ctrl+R")], [Fuzzy search full command history]),
    ([#k("Ctrl+T")], [Fuzzy insert file path at cursor]),
    ([#k("Alt+C")], [Fuzzy `cd` into a subfolder]),
    ([#cmd("cd name")], [Real folder, or best match of visited folders (`zoxide`); `z` is identical]),
    ([#cmd("cdi") / #cmd("zi")], [Pick a visited folder from an interactive list]),
    ([#cmd("cd -")], [Jump back to the previous folder]),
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
    ([#cmd("cheat -d sheet")], [Read a full doc sheet (`git`, `keyboard`, `nvim`, `bash`)]),
    ([#cmd("ls") / #cmd("ll") / #cmd("lt")], [`eza` — icons, git status column, and tree view]),
    ([#cmd("cat file")], [`bat` — syntax-highlighted pager using terminal palette]),
    ([#cmd("pdf file.pdf")], [Open PDF in `zathura`]),
    ([#cmd("pokefetch") / #cmd("rice-greet")], [System info beside a random Pokémon / replay greeting]),
  ))
]

#card(title: "Config & Reloading", tag: "~/dotfiles/home/bash", accent: accent)[
  - *Tracked config:* `~/dotfiles/home/bash/.bashrc` (linked to `~/.bashrc`) and `~/.blerc`, `~/.inputrc`.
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
  #card(title: "Visual Map: ble.sh + fzf Input Flow", tag: "typing less", accent: accent)[
    #kv((
      ([Type `git` + #k("Up")], [Walks *only* past `git ...` commands]),
      ([Grey ghost text], [#k("Right") accepts all · #k("Alt+F") accepts one word]),
      ([#cmd("gs") + #k("Space")], [Expands live to `git status` before you hit Enter]),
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
