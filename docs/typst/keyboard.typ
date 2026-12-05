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
    ([#k("Super")], [Move focus between windows (`Shift` moves window, `Ctrl` switches workspace) — *i3*]),
    ([#k("Alt")], [Move between Neovim splits and tmux panes as one grid — *tmux + nvim*]),
    ([#k("Right Alt")], [Move the text cursor (arrow keys) — *every program (keyd)*]),
  ))
  #v(3pt)
  #tip(accent: accent)[
    Mouse still works everywhere: click to focus, drag borders, wheel scrolls in tmux, #k("Super") + drag moves floating windows.
  ]
]

#card(title: "Caps Lock & Right Alt Layer", tag: "keyd", accent: accent)[
  Config: `~/dotfiles/keyd/default.conf` → `/etc/keyd/default.conf`.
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
  - *Apply edits:* #cmd("sudo install -m644 ~/dotfiles/keyd/default.conf /etc/keyd/default.conf && sudo systemctl restart keyd")
]

#colbreak()

#card(title: "Desktop Keys That Changed", tag: "i3", accent: accent)[
  #kv((
    ([#k("Super+B")], [Focus Thorium or open it (`Alt+B` new win, `Shift+B` profile)]),
    ([#k("Super+Tab")], [Previous workspace (`Shift+Tab` brings window)]),
    ([#k("Super+W")], [Window switcher (was `Super+Tab`)]),
    ([#k("Super+A S D F G")], [Workspaces 1–5 from the home row (`Caps` held: take window along)]),
    ([#k("Super+T")], [Cycle layout: tabbed → split → stacked]),
    ([#k("Super+Shift+F") / #k("O")], [Fullscreen / PDFs (`Super+PrtSc` capture menu)]),
    ([#k("Super+Alt+H J K L")], [Resize directly, no resize mode]),
    ([#k("Super+[") / #k("]")], [Select parent container / back inside]),
    ([#k("Super+Ctrl+H") / #k("L")], [Previous / next workspace (`+Shift` moves to monitor)]),
    ([#k("Super+Shift+G")], [Jump to urgent window]),
    ([#k("Super+;") / #k("Shift+;")], [Show scratchpad / park window (`Super+Space` = launcher)]),
    ([#k("Super+N")], [Notifications]),
    ([#k("Super+Shift+T") then key], [Look: `t` worlds, `n` next, `a` art, `l` live, `s` scene, `w` showcase, `c` cat, `k` kaomoji]),
    ([#k("Super+P") then key], [Displays: `m` mirror, `e` extend, `o` monitor, `l` laptop, `p` menu]),
    ([#k("Super+Shift+Esc")], [Lock screen]),
  ))
]

#colbreak()

#card(title: "tmux (Prefix: Alt+Space)", tag: "tmux.conf", accent: accent)[
  Start with #cmd("t") in any terminal (`sesh` + `zoxide`).
  #v(3pt)
  #kv((
    ([#cmd("t")], [Fuzzy list of running sessions & project folders]),
    ([#k("Alt+h j k l")], [Move across tmux panes and Neovim splits]),
    ([#k("Prefix") #k("|") / #k("-")], [Split right / split below]),
    ([#k("Prefix") #k("c") / #k("Tab")], [New window / last window]),
    ([#k("Prefix") #k("z") / #k("x") / #k("d")], [Zoom pane / close pane / detach session]),
    ([#k("Alt+S") / #k("Prefix+s")], [Sessions popup (`S` tree, `L` last session)]),
    ([#k("Prefix") #k("v")], [Copy mode (`v` select, `y` copy)]),
    ([#k("Prefix") #k("r")], [Reload `tmux.conf`]),
  ))
]

#card(title: "Speed Habits (In Order)", tag: "workflow", accent: accent)[
  + *Caps Lock* for every `Ctrl`. Never reach for the corner key.
  + #k("Ctrl+L") instead of `clear`, #k("Ctrl+D") instead of `exit`, #k("Ctrl+P") for prefix history.
  + #cmd("cd part-of-name") jumps anywhere visited; #cmd("cd -") goes back.
  + One tmux session per project (#cmd("t")), Neovim in one pane, shell in another, #k("Alt+h/l") between them.
  + #k("Super+A S D F G") jump workspaces on the home row; #k("Super+B"), #k("Super+Z"), #k("Super+M") raise apps; #k("Super+Tab") flips workspaces; #k("Super+W") finds any window.
  + Browser: *Vimium C* (below) so #k("f") clicks links from the keyboard.
  + Anything done twice a day without a key: add it to `keys.tsv` or `i3/config`.
]

#card(title: "Browser (Thorium + Vimium C)", tag: "browser", accent: accent)[
  #kv((
    ([#k("f") / #k("F")], [Link hints: click / open in new tab]),
    ([#k("j k") / #k("d u") / #k("gg G")], [Scroll / half-page / top & bottom]),
    ([#k("J K") / #k("x X") / #k("T")], [Tab prev-next / close-reopen / search tabs]),
    ([#k("o O") / #k("H L")], [Open URL or bookmark / back & forward]),
    ([#k("i") / #k("Esc") / #k("?")], [Insert mode / normal mode / all keys]),
    ([#k("k j l f m c t") / #k("< >") / #k("0-9")], [YouTube video page: keys go to the player]),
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
    + #k("Super+B") jumps to Thorium → #k("f") clicks links → #k("J")/#k("K") switches tabs → #k("Super+Tab") snaps back to code.
  ]
  #colbreak()
  #card(title: "Why This Is Effortless (No Mode-Switching Friction)", tag: "habits", accent: accent)[
    - *Zero corner-Ctrl:* #k("Caps Lock") is both #k("Esc") (Vim) and #k("Ctrl") (shell/tmux/browser).
    - *Zero arrow-reach:* #k("RAlt+h j k l") works in text boxes, URL bars, dialogs, and terminals.
    - *Zero tab-hunting:* #k("Super+Tab") ping-pongs between your two active workspaces; #k("Super+W") fuzzy-jumps to any window.
  ]
]
