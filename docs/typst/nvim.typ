#import "template.typ": *

#let accent = rgb("#15803d")

#show: cheatsheet.with(
  title: "Neovim Map & Learning Ladder",
  subtitle: "Space = leader · press Space and wait for which-key",
  badge: "~/.config/nvim",
  accent: accent,
  cols: 1,
)

#columns(3, gutter: 7pt)[

#card(title: "Files, Buffers & Search", tag: "daily", accent: accent)[
  #kv((
    ([#k("Space") #k("Space")], [Find file in project]),
    ([#k("Space+/")], [Grep text in all files]),
    ([#k("Space+,") / #k("Tab")], [Switch buffer (`Shift+Tab` prev)]),
    ([#k("Space+e") / #k("Ctrl+N")], [File tree (`-` opens folder as buffer: edit name = rename, `dd` delete, `:w` apply)]),
    ([#k("Space+f") #k("e")], [*Everything:* any file on disk (`pdf:` `notes/`)]),
    ([#k("Space+f") #k("r h k s d u")], [Recent, help, keymaps, symbols, diagnostics, undo]),
    ([#k("Space+f") #k("w l p t R")], [Word under cursor, lines, projects, TODOs, last picker]),
    ([#k("Space+U")], [Undo tree]),
    ([#k("Space+w") / #k("Ctrl+S")], [Save file]),
    ([#k("Space+b") #k("d") / #k("o")], [Close buffer / close all others]),
    ([#k("Space+S")], [Project search & replace (`grug-far`); visual = selection]),
    ([#k("Space+q") #k("s")], [Restore session for this folder]),
  ))
]

#card(title: "Splits, Motion & Editing", tag: "navigation", accent: accent)[
  #kv((
    ([#k("Space+s") #k("v h x e")], [Split right, below, close, equal]),
    ([#k("Alt+h j k l")], [Move across nvim splits & tmux panes]),
    ([#k("s") + 2 chars], [Jump anywhere on screen (`flash`); `S` by syntax node]),
    ([#k("Ctrl+Space") / #k("Bksp")], [Grow / shrink syntax-node selection (`van`, `]n` `[n`)]),
    ([#k("Ctrl+/")], [Toggle terminal (`Esc Esc` leaves terminal mode)]),
    ([#k("Space+r")], [Run file (py, rs, c, cpp, lua, sh, js) or live Typst PDF]),
    ([#k("Space+c") #k("f")], [Format (auto on save; #k("Space+u") #k("f") toggles)]),
    ([#k("Space+u") …], [Toggles: `w` wrap, `s` spell, `d` diag, `h` hints, `z` zen, `a` anim]),
  ))
  #v(2pt)
  *Completion:* #k("Enter") accept · #k("Tab") / #k("Shift+Tab") walk · #k("Ctrl+Space") open · #k("Ctrl+E") close
]

#colbreak()

#card(title: "LSP, Diagnostics & Git", tag: "code", accent: accent)[
  #kv((
    ([#k("gd") / #k("grr") / #k("K")], [Definition / references / hover docs]),
    ([#k("grn") / #k("gra")], [Rename symbol / code action]),
    ([#k("gri") / #k("gy") / #k("gO")], [Implementations / type / outline]),
    ([#k("Space+c") #k("s R i o")], [Substitute word, rename file, callers, callees]),
    ([#k("Space+c") #k("d")], [Explain diagnostic (`]d` `[d` next / prev)]),
    ([#k("Space+x") #k("x X s r")], [Trouble: project, file, outline, refs (`]q` `[q` walk)]),
    ([#k("Space+g") #k("g")], [Lazygit (`Space` stage, `c` commit, `P` push, `?` keys)]),
    ([#k("]h") / #k("[h")], [Next / prev git hunk (`Space+g` `h` show, `a` stage, `r` reset, `b` blame, `v` diffview, `H` file history)]),
  ))
]

#card(title: "Rust, Debugger & Tests", tag: "tools", accent: accent)[
  #kv((
    ([#k("Space+R") …], [Rust: `r` run, `d` debug, `l` last, `t` test, `m` macro, `e` explain, `D` full err, `c` Cargo.toml (`K` crate versions)]),
    ([#k("F9") #k("F5") #k("F10") #k("F11")], [Breakpoint, start/continue, step over, step into (`Shift+F11` out, `Shift+F5` stop); also `Space+d` `b c o i O t`]),
    ([#k("Space+T") #k("t f a l d")], [Test: nearest, file, all, last, debug (`s` tree, `o` output, `]t` `[t` failed)]),
  ))
]

#card(title: "Tricks & Learning Plan", tag: "Space t", accent: accent)[
  #kv((
    ([#k("Space+t") #k("t")], [One trick to practise]),
    ([#k("F1") / #k("Space+t") #k("l")], [Every Vim command and nvim key, searchable]),
    ([#k("Space+t") #k("k")], [Open the text version of this sheet]),
    ([#k("Space+?") / #k("Space+u") #k("k")], [Keys of this buffer / show the keys you press]),
  ))
  #v(2pt)
  *Plan:* Day 1 `nvim +Tutor` (x2) → Week 1 rung 1 → Week 2 rung 2 → Week 3 rungs 3–4 → Week 4 rungs 5–7 → rung 8.
]

#colbreak()

#card(title: "The 8-Rung Vim Ladder", tag: "mastery", accent: accent)[
  Work one rung at a time until automatic:
  + *Words, not chars:* `w b e`, `0 ^ $`, `f t ; ,`, counts (`3w`, `5j`).
  + *Verb + noun:* `d c y` + `iw i" i( ip` (`a` variants): `ciw`, `ci"`, `dap`, `yip`, `.` to repeat.
  + *Search as motion:* `/word`, `*`, `n`; `d/word`, `cgn` + `.`; `s` + 2 chars (`flash`).
  + *Structure:* `daf`, `cia`, `vif`, #k("Ctrl+Space") grow, `]f [f`, `gS`, `ysiw"` `cs"'` `ds"`.
  + *Registers & macros:* `"0p`, `"ay`, #k("Ctrl+R") in insert; `qa … q`, `@a`, `:'<,'>normal @a`.
  + *Command line:* `:%s/old/new/gc`, `:g/pat/d`, `:g/pat/normal …`, `:'<,'>!sort`, `q:`.
  + *Lists:* #k("Space+/") then #k("Ctrl+Q") → quickfix; `:cdo s/a/b/ | update`.
  + *Jumps & marks:* #k("Ctrl+O") #k("Ctrl+I"), `g;`, `gi`, `ma` `'a`, #k("Ctrl+^").
]

#card(title: "Config Layout (~/dotfiles/home/nvim)", tag: "files", accent: accent)[
  #kv((
    ([`init.lua`], [Entry: loads `config/*`]),
    ([`lua/config/`], [`options`, `keymaps`, `autocmds`, `lazy`]),
    ([`lua/plugins/ui.lua`], [`snacks`, `which-key`, `lualine`, icons, markdown]),
    ([`lua/plugins/editor.lua`], [`mini`, `flash`, `oil`, `gitsigns`, sessions]),
    ([`lua/plugins/coding.lua`], [`treesitter`, `blink.cmp`, `conform`]),
    ([`lua/plugins/lsp.lua`], [`lua`, `py` (ty+ruff), `c/c++`, `typst`, `bash`]),
    ([`lua/plugins/lang.lua`], [`rustaceanvim`, `crates.nvim`]),
    ([`lua/plugins/tools.lua`], [`dap` (debugpy, gdb), `neotest`]),
    ([`lua/rice/`], [`run`, `evry`, `tricks`, `typst`]),
  ))
]
] // end Page 1 columns

#pagebreak()

#section-banner("Visual Aids & Zero-Mouse Editing Flow", subtitle: "Vim grammar · line motion targets · multi-file refactors without leaving the keyboard", accent: accent)
#v(4pt)

#grid(
  columns: (1fr, 1.25fr),
  gutter: 8pt,
  [
    #card(title: "Visual Map: Vim Grammar (Verb + Scope + Object)", tag: "muscle memory", accent: accent)[
      #align(center)[
        #grid(
          columns: (auto, auto, auto, auto, auto),
          gutter: 4pt,
          align: center + horizon,
          node("Verb", sub: "d c y v", accent: accent),
          arrow(accent: accent),
          node("Scope", sub: "i (inner) / a (around)", accent: rgb("#0f766e")),
          arrow(accent: accent),
          node("Object", sub: "w \" ( p f a", accent: rgb("#4338ca")),
        )
      ]
      #v(4pt)
      #kv((
        ([#cmd("ciw")], [Change inside word (cursor anywhere in word)]),
        ([#cmd("da\"")], [Delete around quotes (including the quotes)]),
        ([#cmd("vif")], [Visually select inside function (`daf` deletes whole fn)]),
        ([#cmd("cia")], [Change inside function argument]),
        ([#cmd("ysiw\"")], [Surround word with `"` (`cs"'` swap, `ds"` remove)]),
      ))
    ]
  ],
  [
    #card(title: "Visual Map: Line & Screen Motions", tag: "where keys land", accent: accent)[
      #box(
        width: 100%,
        fill: rgb("#f3efe8"),
        stroke: 0.6pt + card-border,
        radius: 3.5pt,
        inset: 6pt,
        [
          #text(font: "JetBrainsMono NF", size: 7.5pt)[
            `  let total = compute_sum(items, 42);`
          ]
          #v(3pt)
          #grid(
            columns: (1fr, 1fr, 1fr),
            gutter: 4pt,
            [
              #k("0") col 0 · #k("^") `let`\
              #k("w") next word · #k("b") back\
              #k("e") end of word · #k("$") `;`
            ],
            [
              #k("f(") jump onto `(`\
              #k("t;") jump before `;`\
              #k(";") repeat · #k(",") reverse
            ],
            [
              #k("s") + 2 chars (`flash`)\
              #k("Ctrl+Space") grow AST\
              #k("F1") search every key
            ],
          )
        ],
      )
      #v(3pt)
      #tip(accent: accent)[
        *Golden Rule:* Never hold `j` or `l`. Use relative line numbers (`5j`), `/word`, `s` + 2 chars, or #k("Space") #k(",") open buffers.
      ]
    ]
  ],
)

#v(2pt)

#columns(3, gutter: 7pt)[
  #card(title: "Flow 1: Project-Wide Refactor", tag: "quickfix", accent: accent)[
    + #k("Space+/") → type pattern → #k("Ctrl+Q") sends all hits to quickfix.
    + Run `:cdo s/old/new/gc | update` to review & save every file.
    + #k("Space+x") #k("x") verifies zero remaining diagnostics.
  ]
  #colbreak()
  #card(title: "Flow 2: Edit & Run", tag: "fast loop", accent: accent)[
    + #k("Space") #k("Space") opens the file, then the test file.
    + #k("Space+r") runs the file you are in.
    + #k("Tab") / #k("Shift+Tab") walk the open buffers; #k("Space") #k(",") lists them all.
  ]
  #colbreak()
  #card(title: "Flow 3: Git Hunk to PR", tag: "lazygit", accent: accent)[
    + #k("]h") / #k("[h") reviews your own changes hunk by hunk.
    + #k("Space+g") #k("g") opens lazygit: #k("Space") stages, #k("c") commits, #k("P") pushes.
    + Zero terminal switching, zero mouse.
  ]
]
