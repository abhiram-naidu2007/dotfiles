#import "template.typ": *

#let accent = rgb("#0f766e")

#show: cheatsheet.with(
  title: "Keyboard & tmux",
  subtitle: "One rule for every program: h j k l = left, down, up, right",
  badge: "keyd + tmux",
  accent: accent,
  cols: 1,
)

#columns(3, gutter: 7pt)[

#card(title: "The Universal h j k l Rule", tag: "core", accent: accent)[
  The modifier decides how far #k("h") #k("j") #k("k") #k("l") reaches:
  #v(3pt)
  #kv((
    ([#k("Super")], [Move focus between windows (`Shift` moves the window, `Ctrl` + `j k` workspaces, `Ctrl` + `h l` monitors) — *niri*]),
    ([#k("Alt")], [Move between Neovim splits and tmux panes as one grid — *tmux + nvim*]),
    ([#k("Right Alt")], [Move the text cursor (arrow keys) — *every program (keyd)*]),
  ))
  #v(3pt)
  #tip(accent: accent)[
    Mouse still works everywhere: click to focus, drag borders, wheel scrolls in tmux, #k("Super") + drag moves floating windows.
  ]
]

#card(title: "Caps Lock & Right Alt Layer", tag: "keyd", accent: accent)[
  Config: `~/dotfiles/system/keyd/default.conf` → `/etc/keyd/default.conf`.
  #v(3pt)
  #kv((
    ([#k("Caps Lock")], [Tap = #k("Esc"), Hold = #k("Ctrl") (corner `Ctrl` still works)]),
    ([#k("RAlt+h j k l")], [Arrow keys everywhere]),
    ([#k("RAlt+u") / #k("o")], [#k("Home") / #k("End")]),
    ([#k("RAlt+i") / #k(",")], [#k("PgUp") / #k("PgDn")]),
    ([#k("RAlt+Bksp")], [#k("Delete")]),
    ([#k("RAlt+s") / #k("d")], [Volume down / up]),
    ([#k("RAlt+a") / #k("f")], [Previous / Next track]),
    ([#k("RAlt+Space")], [Play / Pause]),
    ([#k("RAlt+z")], [Mute]),
    ([#k("RAlt+x") / #k("c")], [Brightness down / up]),
  ))
  #v(3pt)
  - Combine with #k("Shift") or #k("Ctrl") to select or jump by word.
  - *Stuck keyboard:* #k("Bksp+Esc+Enter") stops `keyd`.
  - *Apply edits:* #cmd("sudo install -m644 ~/dotfiles/system/keyd/default.conf /etc/keyd/default.conf && sudo systemctl restart keyd")
]

#colbreak()

#card(title: "Windows & Workspaces", tag: "niri", accent: accent)[
  #kv((
    ([#k("Super+H J K L")], [Focus (`Shift`: move the window)]),
    ([#k("Super+1 – 0")], [Workspace n (`Shift`: take the column along, `Ctrl`: send it and stay)]),
    ([#k("Super+U")], [Last workspace, there and back]),
    ([#k("Super+Shift+Tab")], [Overview of every workspace]),
    ([#k("Super+Ctrl+J K")], [Next / previous workspace (`Shift`: move it)]),
    ([#k("Super+Ctrl+H L")], [Left / right monitor (`Shift`: move workspace there)]),
    ([#k("Super+W")], [Every open window in a list]),
    ([#k("Super+Q")], [Close the window]),
    ([#k("Super+F")], [Maximise column (`Shift`: fullscreen, `Ctrl`: fill free space)]),
    ([#k("Super+T")], [Column as tabs, or split again]),
    ([#k("Super+[") / #k("]")], [Stack the window into the left / right column]),
    ([#k("Super+Shift+Space")], [Float or tile (`Alt`: focus the other kind)]),
    ([#k("Super+Shift+O")], [Pin the window on every workspace]),
    ([#k("Super+Alt+H J K L")], [Resize (`R`: preset widths, `C`: centre)]),
    ([#k("Super+D") / #k("G")], [Show the desktop / showcase]),
    ([#k("Alt+Tab")], [Recent windows (#k("Alt+`"): same app)]),
  ))
]

#colbreak()

#card(title: "Apps & Panels", tag: "open it", accent: accent)[
  #kv((
    ([#k("Super+Enter") / #k(";")], [Terminal / drop-down terminal]),
    ([#k("Super+Space") / #k("O")], [Launcher / find files]),
    ([#k("Super+B E A V")], [Thorium, Files, Claude, VS Code; again: next window]),
    ([#k("Super+Shift+B") / #k("E")], [Browser profile / new Files window]),
    ([#k("Super+M") / #k("Z")], [Music / WhatsApp]),
    ([#k("Super+Shift+N")], [Notes (`Ctrl`: quick note)]),
    ([#k("Super+I N Y C")], [Control centre, notifications, calendar, clipboard]),
    ([#k("Super+,")], [Settings]),
    ([#k("Super+/")], [Search all keys (`Shift`: keyboard picture)]),
  ))
]

#card(title: "Screen, Tools & Session", tag: "do it", accent: accent)[
  #kv((
    ([#k("Super+S")], [Screenshot (`Shift`: draw on it, `Ctrl`: copy its text)]),
    ([#k("PrtSc") / #k("Alt+PrtSc")], [Whole screen / focused window]),
    ([#k("Super+PrtSc")], [Capture menu]),
    ([#k("Super+Ctrl+R") / #k("Z")], [Record on, off / zoom into the screen]),
    ([#k("Super+R")], [Click by letters (`Shift`: exact spot)]),
    ([#k("Super+.") / #k("Super+Shift+P")], [Emoji and symbols / colour picker]),
    ([#k("Super+Shift+Enter")], [Send the selected text where it belongs]),
    ([#k("Super+Shift+W") / #k("T")], [World and wallpaper / night or paper]),
    ([#k("Super+Shift+D") / #k("Y")], [Do Not Disturb / focus 25 min]),
    ([#k("Super+P")], [Display layout (`Ctrl`: power profile)]),
    ([#k("Super+Esc")], [Power menu (`Shift`: lock)]),
    ([#k("Super+Alt+Esc")], [Let a game or VM have the keys]),
  ))
]

] // end Page 1 columns

#pagebreak()

#section-banner("Visual Aids & Zero-Mouse Flow", subtitle: "Never leave home row · one muscle memory across OS, terminal, editor & browser", accent: accent)
#v(4pt)

#grid(
  columns: (1.35fr, 1fr),
  gutter: 8pt,
  [
    #card(title: "Visual Map: keyd Home-Row & Right-Alt Layer", tag: "hardware layer", accent: accent)[
      #let kbox(top, sub: none, fill: key-bg, border: key-border, w: 28pt) = box(
        width: w,
        height: 23pt,
        fill: fill,
        stroke: (top: 0.6pt + border, left: 0.6pt + border, right: 0.6pt + border, bottom: 1.5pt + border.darken(15%)),
        radius: 3pt,
        inset: 2pt,
        align(center + horizon)[
          #text(font: "JetBrainsMono NF", size: 6.8pt, weight: "bold", fill: ink, top)
          #if sub != none [ \ #text(size: 5.3pt, fill: accent.darken(15%), weight: "semibold", sub) ]
        ],
      )
      #align(center)[
        // Row 1: Q..P
        #stack(dir: ltr, spacing: 2.5pt,
          kbox("Q"), kbox("W"), kbox("E"), kbox("R"), kbox("T"), kbox("Y"),
          kbox("U", sub: "Home", fill: accent.lighten(88%), border: accent.lighten(30%)),
          kbox("I", sub: "PgUp", fill: accent.lighten(88%), border: accent.lighten(30%)),
          kbox("O", sub: "End", fill: accent.lighten(88%), border: accent.lighten(30%)),
          kbox("P"),
          kbox("Bksp", sub: "Del", fill: accent.lighten(88%), border: accent.lighten(30%), w: 34pt),
        )
        #v(2.5pt)
        // Row 2: Caps, A..L
        #stack(dir: ltr, spacing: 2.5pt,
          kbox("Caps", sub: "Esc/Ctrl", fill: rgb("#fef3c7"), border: rgb("#d97706"), w: 40pt),
          kbox("A", sub: "Prev", fill: rgb("#e0f2fe"), border: rgb("#0284c7")),
          kbox("S", sub: "Vol-", fill: rgb("#e0f2fe"), border: rgb("#0284c7")),
          kbox("D", sub: "Vol+", fill: rgb("#e0f2fe"), border: rgb("#0284c7")),
          kbox("F", sub: "Next", fill: rgb("#e0f2fe"), border: rgb("#0284c7")),
          kbox("G"),
          kbox("H", sub: "←", fill: accent.lighten(82%), border: accent),
          kbox("J", sub: "↓", fill: accent.lighten(82%), border: accent),
          kbox("K", sub: "↑", fill: accent.lighten(82%), border: accent),
          kbox("L", sub: "→", fill: accent.lighten(82%), border: accent),
          kbox(";"),
        )
        #v(2.5pt)
        // Row 3: Z..comma
        #stack(dir: ltr, spacing: 2.5pt,
          kbox("Shift", w: 46pt),
          kbox("Z", sub: "Mute", fill: rgb("#e0f2fe"), border: rgb("#0284c7")),
          kbox("X", sub: "Bri-", fill: rgb("#e0f2fe"), border: rgb("#0284c7")),
          kbox("C", sub: "Bri+", fill: rgb("#e0f2fe"), border: rgb("#0284c7")),
          kbox("V"), kbox("B"), kbox("N"), kbox("M"),
          kbox(",", sub: "PgDn", fill: accent.lighten(88%), border: accent.lighten(30%)),
          kbox("."), kbox("/"),
        )
        #v(2.5pt)
        // Row 4: Space + RAlt
        #stack(dir: ltr, spacing: 2.5pt,
          kbox("Ctrl", w: 32pt), kbox("Super", w: 32pt), kbox("Alt", w: 28pt),
          kbox("Space", sub: "Play/Pause", fill: rgb("#e0f2fe"), border: rgb("#0284c7"), w: 120pt),
          kbox("RAlt", sub: "HOLD LAYER", fill: accent.lighten(78%), border: accent, w: 56pt),
        )
      ]
      #v(3pt)
      #tip(accent: accent)[
        *Thumb + Home Row:* Hold #k("RAlt") with your right thumb. Right hand navigates (`h j k l`, `u/o`, `i/,`); left hand controls media & brightness (`a s d f`, `z x c`, `Space`).
      ]
    ]
  ],
  [
    #card(title: "Visual Map: One Grid (Alt + h j k l)", tag: "tmux + nvim", accent: accent)[
      #align(center)[
        #box(
          width: 100%,
          fill: rgb("#f3efe8"),
          stroke: 0.7pt + card-border,
          radius: 4pt,
          inset: 5pt,
          [
            #text(font: "JetBrainsMono NF", size: 6.3pt, fill: ink-muted)[tmux session: *project* (`t`)]
            #v(3pt)
            #grid(
              columns: (1.2fr, 1fr),
              gutter: 4pt,
              box(
                fill: card-bg, stroke: 0.7pt + accent, radius: 3pt, inset: 4pt,
                [
                  #text(size: 6.5pt, weight: "bold", fill: accent)[Neovim]
                  #v(2pt)
                  #grid(
                    columns: (1fr, 1fr),
                    gutter: 3pt,
                    box(fill: accent.lighten(92%), stroke: 0.5pt + accent.lighten(40%), radius: 2pt, inset: 4pt, align(center)[*code.rs*\ #text(size: 5.8pt)[split 1]]),
                    box(fill: accent.lighten(95%), stroke: 0.5pt + card-border, radius: 2pt, inset: 4pt, align(center)[*lib.rs*\ #text(size: 5.8pt)[split 2]]),
                  )
                  #v(2pt)
                  #align(center)[#k("Alt+h") #arrow(accent: accent) #k("Alt+l")]
                ],
              ),
              box(
                fill: card-bg, stroke: 0.7pt + ink-muted, radius: 3pt, inset: 4pt,
                [
                  #text(size: 6.5pt, weight: "bold", fill: ink)[Shell Pane]
                  #v(4pt)
                  #align(center)[
                    `cargo test`\ `git status`\
                    #v(4pt)
                    #text(size: 6pt, fill: accent)[← #k("Alt+h") crosses border]
                  ]
                ],
              ),
            )
          ],
        )
      ]
    ]
  ],
)

#v(2pt)

#columns(2, gutter: 8pt)[
  #card(title: "Fluid Zero-Mouse Loop: Code → Test → Docs → Back", tag: "workflow", accent: accent)[
    + #k("Super+Enter") → #cmd("t") → type project name → #k("Enter") (opens tmux session).
    + Edit in Neovim → #k("Space+r") runs file, or #k("Alt+l") jumps to shell pane.
    + Run tests → #k("Alt+h") back to Neovim → #k("Space+g") #k("g") to stage & commit in lazygit.
    + #k("Super+B") jumps to Thorium → #k("Super+R") puts letters on every link → #k("Ctrl+Tab") switches tabs → #k("Super+U") snaps back to code.
  ]
  #colbreak()
  #card(title: "Why This Is Effortless (No Mode-Switching Friction)", tag: "habits", accent: accent)[
    - *Zero corner-Ctrl:* #k("Caps Lock") is both #k("Esc") (Vim) and #k("Ctrl") (shell/tmux/browser).
    - *Zero arrow-reach:* #k("RAlt+h j k l") works in text boxes, URL bars, dialogs, and terminals.
    - *Zero tab-hunting:* #k("Super+U") ping-pongs between your two active workspaces; #k("Super+W") fuzzy-jumps to any window.
  ]
]

#v(2pt)

#columns(2, gutter: 8pt)[
#card(title: "tmux (Prefix: Alt+Space)", tag: "tmux.conf", accent: accent)[
  Start with #cmd("t") in any terminal (`sesh` + `zoxide`).
  #v(3pt)
  #kv((
    ([#cmd("t")], [Fuzzy list of running sessions & project folders]),
    ([#k("Alt+h j k l")], [Move across tmux panes and Neovim splits]),
    ([#k("Prefix") #k("|") / #k("-")], [Split right / split below]),
    ([#k("Prefix") #k("c") / #k("Tab")], [New window / last window]),
    ([#k("Prefix") #k("z") / #k("x") / #k("d")], [Zoom pane / close pane / detach session]),
    ([#k("Prefix") #k("s") / #k("g")], [Sessions popup (`S` tree, `L` last) / lazygit popup]),
    ([#k("Prefix") #k("h j k l") / #k("H J K L")], [Move to pane / resize it]),
    ([#k("Prefix") #k("v")], [Copy mode (`v` select, `y` copy)]),
    ([#k("Prefix") #k("r")], [Reload `tmux.conf`]),
  ))
]
#colbreak()
#card(title: "Speed Habits (In Order)", tag: "workflow", accent: accent)[
  + *Caps Lock* for every `Ctrl`. Never reach for the corner key.
  + #k("Ctrl+L") instead of `clear`, #k("Ctrl+D") instead of `exit`, #k("Ctrl+P") for prefix history.
  + #cmd("cd part-of-name") jumps anywhere visited; #cmd("cd -") goes back.
  + One tmux session per project (#cmd("t")), Neovim in one pane, shell in another, #k("Alt+h/l") between them.
  + #k("Super+1") to #k("5") for workspaces; #k("Super+B E A V Z M") raise apps; #k("Super+U") flips workspaces; #k("Super+W") finds any window.
  + Anything done twice a day without a key: add it to `keys.tsv` or the niri config.
]
]
