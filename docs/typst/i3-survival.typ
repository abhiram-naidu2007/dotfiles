#import "template.typ": *

#let accent = rgb("#4338ca")

#show: cheatsheet.with(
  title: "i3 & Desktop Survival Sheet",
  subtitle: "Super = Windows key · Super+/ searches every desktop key & command",
  badge: "~/.config/i3/config",
  accent: accent,
  cols: 1,
)

#columns(3, gutter: 7pt)[

#card(title: "Lost or Stuck?", tag: "emergency", accent: accent)[
  #kv((
    ([#k("Super+Esc")], [Power menu (lock, logout, suspend, reboot, off)]),
    ([#k("Ctrl+Alt+F3")], [Text console: log in, run `startxfce4` or reboot]),
    ([Login screen], [Choose *Xfce Session* for the untouched old desktop]),
    ([#k("Esc") / #k("Enter")], [Leave a key mode (after `Super+Shift+T` or `Super+P`)]),
    ([#k("Alt+F4")], [Force-close a window if `Super+Q` fails]),
  ))
]

#card(title: "Launch & Find Things", tag: "open", accent: accent)[
  #kv((
    ([#k("Super+Enter")], [Terminal (`bash`) — also #k("Ctrl+Alt+T")]),
    ([#k("Super+Space")], [Launcher, *Apps* tab (or left icon on bar)]),
    ([#k("Super+O")], [Find *any file* on disk live (`evry`)]),
    ([#k("Super+Shift+O")], [PDFs, newest first (opens `zathura`)]),
    ([#k("Super+=")], [Calculator (`qalc`): `sqrt(2)`, `20!`, `5 km to mi`; Enter copies]),
    ([#k("Super+U")], [Web: bookmarks across profiles, or open URL / search]),
    ([#k("Super+W")], [Window switcher across all workspaces]),
    ([#k("Super+B")], [Thorium (`Alt+B` new win, `Shift+B` profile)]),
    ([#k("Super+E") / #k("Super+Z")], [File manager / WhatsApp (`Shift+Z` quits)]),
    ([#k("Super+C") / #k("Super+`")], [Clipboard history / Drop-down terminal]),
    ([#k("Super+Shift+Esc")], [Lock screen · #k("Super+Shift+G") jump to urgent window]),
  ))
  #v(2pt)
  #tip(accent: accent)[
    *Launcher tips:* #k("Ctrl+Tab") next tab · `=2^10` calc · `?words` web search. On a file: #k("Enter") open, #k("Shift+Enter") folder, #k("Ctrl+Y") copy path, #k("Ctrl+T") terminal, #k("Ctrl+O") edit. Filters: `pdf:` `doc:` `img:` `code:` `ext:rs` `notes/`.
  ]
]

#colbreak()

#card(title: "Windows (Tiling)", tag: "layout", accent: accent)[
  #kv((
    ([#k("Super+Q")], [Close focused window]),
    ([#k("Super+h j k l")], [Move focus (or arrow keys)]),
    ([#k("Super+Shift+h j k l")], [Move / swap window]),
    ([#k("Super+Alt+h j k l")], [Resize directly (hold `Super+Alt`, tap)]),
    ([#k("Super+Shift+F")], [Fullscreen on / off]),
    ([#k("Super+Shift+Space")], [Float on / off (`Super` + drag moves)]),
    ([#k("Super+T")], [Cycle layout: tabbed → split → stacked]),
    ([#k("Super+[") / #k("]")], [Select parent frame / back inside]),
    ([#k("Super+V") / #k("Shift+V")], [Next window opens below / beside]),
  ))
]

#card(title: "Workspaces & Monitors", tag: "screens", accent: accent)[
  #kv((
    ([#k("Super+A S D F G")], [Workspaces 1–5 from the home row (`+Caps` takes window along)]),
    ([#k("Super+1..0")], [Go to workspace 1–10 (`+Shift` sends window)]),
    ([#k("Super+Tab")], [Toggle previous workspace (`+Shift` brings window)]),
    ([#k("Super+Ctrl+H") / #k("L")], [Prev / next workspace (`+Shift` moves to monitor)]),
    ([#k("Super+;") / #k("Shift+;")], [Show scratchpad / park window aside]),
    ([#k("Super+P") then key], [Displays: `m` mirror, `e` extend, `o` monitor, `l` laptop, `p` menu]),
  ))
  #v(2pt)
  *i3 itself:* #k("Super+Shift+C") reload config · #k("Super+Shift+R") restart i3.
]

#card(title: "Screenshots & Recording", tag: "capture", accent: accent)[
  #kv((
    ([#k("Print")], [Full screen (`~/Pictures` + clipboard)]),
    ([#k("Super+Shift+S")], [Select area or click a window]),
    ([#k("Super+PrtSc")], [Capture menu (area, window, screen, video)]),
    ([#k("Super+Ctrl+R")], [Toggle area recording (`~/Videos`; island shows REC)]),
  ))
]

#colbreak()

#card(title: "Shell, Bar & Quick Settings", tag: "loka", accent: accent)[
  #kv((
    ([#k("Super+X") / #k("Super+I")], [Control centre / Quick settings]),
    ([#k("Super+N") / #k("Super+Y")], [Notifications / Calendar]),
    ([#k("Super+Shift+D")], [Do Not Disturb]),
  ))
  - *Bar:* Left click tray icons = page; right click = `nm-connection-editor`, `blueman`, `pavucontrol`. Wheel over speaker = volume, middle click = mute.
]

#card(title: "Look, Worlds & Music", tag: "rice + limusic", accent: accent)[
  #kv((
    ([#k("Super+Shift+T") then `t` / `n`], [Worlds card picker / next world (Signal → Velvet → Prism → Noir)]),
    ([#k("Super+Shift+T") then `a l s`], [New math art / live wallpaper toggle / next scene]),
    ([#k("Super+Shift+T") then `w c k`], [Showcase (first free ws) / desktop cat / kaomoji]),
    ([#k("Super+M")], [Toggle `limusic` scratchpad (`Ctrl+K` search, `Ctrl+H` keys)]),
    ([#k("RAlt+a") / #k("Space") / #k("f")], [Prev / Play-Pause / Next (`s/d` vol, `z` mute, `x/c` bright)]),
  ))
  - Mood (night / paper e-ink): #k("Super+I") or #cmd("rice mode next").
]

#card(title: "Zathura (PDF Reader)", tag: "F1 in app", accent: accent)[
  #kv((
    ([`j k h l` / `d u` / `J K`], [Scroll / half-page / full page (`gg` `G` `12G`)]),
    ([`/` `n` `N` · `Tab` · `f`], [Search · outline · follow link]),
    ([`a` / `s` / `+ -` / `D`], [Fit page / fit width / zoom / two-page]),
    ([#k("Alt+1..4")], [Palette / paper / night / original doc colours (`i` toggle)]),
    ([`F11` / `r` / #k("Ctrl+N") / `q`], [Fullscreen / reload / status bar / quit]),
  ))
]
] // end Page 1 columns

#pagebreak()

#section-banner("Visual Aids & Zero-Mouse Desktop Flow", subtitle: "Tiling geometry · workspace ping-pong · launcher power-user chains", accent: accent)
#v(4pt)

#grid(
  columns: (1.2fr, 1fr),
  gutter: 8pt,
  [
    #card(title: "Visual Map: Layouts (Super+T) & Container Tree", tag: "tiling", accent: accent)[
      #grid(
        columns: (1fr, 1fr, 1fr),
        gutter: 5pt,
        box(fill: rgb("#f3efe8"), stroke: 0.6pt + card-border, radius: 3pt, inset: 4pt, [
          #align(center)[*Tabbed* (`Super+T`)]
          #v(2pt)
          #grid(columns: (1fr, 1fr), gutter: 1.5pt,
            box(fill: accent, radius: (top: 2pt), inset: 2pt, align(center)[#text(size: 5.5pt, fill: white, weight: "bold")[Term]]),
            box(fill: card-border, radius: (top: 2pt), inset: 2pt, align(center)[#text(size: 5.5pt)[Web]]),
          )
          #box(width: 100%, height: 22pt, fill: card-bg, stroke: 0.7pt + accent, align(center + horizon)[#text(size: 6pt)[Active Tab]])
        ]),
        box(fill: rgb("#f3efe8"), stroke: 0.6pt + card-border, radius: 3pt, inset: 4pt, [
          #align(center)[*Side-by-Side*]
          #v(2pt)
          #grid(columns: (1fr, 1fr), gutter: 2pt,
            box(height: 30pt, fill: card-bg, stroke: 0.7pt + accent, radius: 2pt, align(center + horizon)[#text(size: 6pt)[Win 1]]),
            box(height: 30pt, fill: card-bg, stroke: 0.5pt + card-border, radius: 2pt, align(center + horizon)[#text(size: 6pt)[Win 2]]),
          )
        ]),
        box(fill: rgb("#f3efe8"), stroke: 0.6pt + card-border, radius: 3pt, inset: 4pt, [
          #align(center)[*Stacked*]
          #v(2pt)
          #box(width: 100%, fill: accent, inset: 2pt, radius: 1.5pt, [#text(size: 5.5pt, fill: white, weight: "bold")[Win 1 (active)]])
          #v(1pt)
          #box(width: 100%, fill: card-border, inset: 2pt, radius: 1.5pt, [#text(size: 5.5pt)[Win 2]])
          #v(1pt)
          #box(width: 100%, height: 12pt, fill: card-bg, stroke: 0.5pt + accent, radius: 1.5pt)
        ]),
      )
      #v(4pt)
      - *Resize without modes:* Hold #k("Super+Alt") and tap #k("h") #k("j") #k("k") #k("l").
      - *Move whole groups:* #k("Super+[") selects parent container → #k("Super+Shift+1..0") moves the whole group → #k("Super+]") steps back inside.
    ]
  ],
  [
    #card(title: "Visual Map: Workspaces & Floating Scratchpads", tag: "screens", accent: accent)[
      #grid(
        columns: (1fr, 1fr, 1fr, 1fr),
        gutter: 3pt,
        node("Super+A", sub: "WS 1 Terminal", accent: accent),
        node("Super+S", sub: "WS 2 Thorium", accent: accent),
        node("Super+D", sub: "WS 3 Files", accent: accent),
        node("Super+F G", sub: "WS 4–5 · 1..0 rest", accent: ink-muted),
      )
      #v(3pt)
      #align(center)[
        #k("Super+Tab") #arrow(accent: accent) instant ping-pong between last two workspaces
      ]
      #v(3pt)
      #grid(
        columns: (1fr, 1fr, 1fr),
        gutter: 3pt,
        node("Super+`", sub: "Dropterm", accent: rgb("#0f766e")),
        node("Super+M", sub: "limusic", accent: rgb("#0f766e")),
        node("Super+;", sub: "Scratchpad", accent: rgb("#0f766e")),
      )
    ]
  ],
)

#v(2pt)

#columns(3, gutter: 7pt)[
  #card(title: "Flow: Find & Edit Any File in 2s", tag: "evry", accent: accent)[
    #k("Super+O") → type partial name (e.g. `notes/todo` or `pdf:report`) → #k("Ctrl+O") opens in Neovim, #k("Ctrl+T") opens terminal there, or #k("Enter") launches it.
  ]
  #colbreak()
  #card(title: "Flow: Park & Recall Anything", tag: "scratchpad", accent: accent)[
    Have a terminal or reference doc you need across workspaces? #k("Super+Shift+;") parks it in the scratchpad; #k("Super+;") pops it over *any* workspace and hides it again.
  ]
  #colbreak()
  #card(title: "Flow: Multi-Monitor & Capture", tag: "display", accent: accent)[
    Plug in monitor → #k("Super+P") then `e` extends right → #k("Super+Ctrl+Shift+L") throws current workspace over. Need a clip? #k("Super+Ctrl+R") records area with live `REC` pill.
  ]
]

#v(4pt)
#columns(3, gutter: 7pt)[
  #card(title: "Jump, Point & Pick", tag: "hop", accent: accent)[
    #kv((
      ([#k("Super+'")], [A letter on every window and tab (`Shift`+letter swaps)]),
      ([#k("Super+R")], [Hints: letters on links and buttons in the browser; elsewhere the keyboard pointer]),
      ([#k("Super+Ctrl+Up") / #k("Down")], [Mission Control / show the desktop]),
      ([#k("Super+.")], [Emoji, symbols, kaomoji, snippets]),
      ([#k("Super+Shift+Enter")], [Plumb the selection: `file:42`, URL, DOI, `5 km to mi`, `#ff8800` (`Ctrl`: choose)]),
      ([#k("Super+Shift+P")], [Colour picker, hex to the clipboard]),
    ))
  ]
  #colbreak()
  #card(title: "Trackpad", tag: "like a Mac", accent: accent)[
    #kv((
      ([3 fingers ← →], [Next / previous workspace, one per swipe]),
      ([3 fingers ↑ ↓], [Mission Control / window letters]),
      ([4 fingers ← →], [Take the window along]),
      ([4 fingers ↑ ↓], [Launcher / notifications]),
      ([Pinch in / out], [Launcher / show the desktop]),
      ([Corners], [↖ Mission Control · ↗ notifications · ↘ desktop]),
    ))
    #v(2pt)
    Natural scrolling, two-finger click = right click, three = middle. Edit: `~/.config/hop/hop.conf`.
  ]
  #colbreak()
  #card(title: "Focus, Power, Sound & niri", tag: "daily", accent: accent)[
    #kv((
      ([#k("Super+Alt+F")], [Focus: 25 quiet minutes, a chime at the end]),
      ([#k("Super+Shift+D")], [Do not disturb: arrivals quiet, your actions still answer]),
      ([#k("Super+Ctrl+P")], [Power profile (auto: mains fast, battery balanced, 20 % saver)]),
      ([niri], [Columns scroll sideways · #k("Super+Alt+R") width · #k("Super+Shift+M") full · #k("Alt+Tab") recent]),
      ([#cmd("dots doctor")], [Something broke: checks, services, errors, stale builds]),
    ))
    #v(2pt)
    Sounds: rising = yes / on, falling = no / off.
  ]
]
