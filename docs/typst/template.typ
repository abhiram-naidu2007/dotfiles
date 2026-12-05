// Shared aesthetic cheatsheet template for ~/dotfiles/docs

#let ink = rgb("#1c1917")
#let ink-muted = rgb("#57534e")
#let ink-faint = rgb("#78716c")
#let page-bg = rgb("#faf8f5")
#let card-bg = rgb("#ffffff")
#let card-border = rgb("#e5e0d8")
#let code-bg = rgb("#f3efe8")
#let key-bg = rgb("#f5f3ef")
#let key-border = rgb("#d6d0c4")
#let key-shadow = rgb("#bfb8aa")

// Render a single keycap
#let keycap(label) = box(
  fill: key-bg,
  stroke: (
    top: 0.5pt + key-border,
    left: 0.5pt + key-border,
    right: 0.5pt + key-border,
    bottom: 1.3pt + key-shadow,
  ),
  radius: 2.5pt,
  inset: (x: 3.5pt, y: 1.5pt),
  baseline: 15%,
  text(
    font: "JetBrainsMono NF",
    size: 6.8pt,
    weight: "semibold",
    fill: ink,
    label,
  ),
)

// Render a key combo like "Super+Shift+S" as joined keycaps without mid-combo wrapping
#let k(combo) = {
  let parts = combo.split("+")
  box(
    for (i, p) in parts.enumerate() {
      if i > 0 {
        text(size: 6.5pt, fill: ink-faint, weight: "medium")[+]
      }
      keycap(p.trim())
    }
  )
}

// Inline command / code pill
#let cmd(body) = box(
  fill: code-bg,
  radius: 2.5pt,
  inset: (x: 3.5pt, y: 1.5pt),
  baseline: 15%,
  text(
    font: "JetBrainsMono NF",
    size: 6.8pt,
    fill: ink,
    body,
  ),
)

// Muted note / tip callout
#let tip(accent: rgb("#4338ca"), body) = block(
  width: 100%,
  fill: accent.lighten(93%),
  stroke: (left: 2pt + accent),
  radius: (right: 3pt),
  inset: (x: 6pt, y: 4.5pt),
  text(size: 7.2pt, fill: ink, body),
)

// Card container for a section
#let card(title: none, tag: none, accent: rgb("#4338ca"), body) = block(
  width: 100%,
  breakable: false,
  fill: card-bg,
  stroke: 0.6pt + card-border,
  radius: 4.5pt,
  inset: (x: 7.5pt, y: 6.5pt),
  above: 5.5pt,
  below: 5.5pt,
  [
    #if title != none [
      #grid(
        columns: (1fr, auto),
        align: (left + horizon, right + horizon),
        [
          #box(
            inset: (left: 5pt),
            stroke: (left: 2.2pt + accent),
            text(size: 8.5pt, weight: "bold", fill: ink, tracking: -0.1pt, title),
          )
        ],
        [
          #if tag != none {
            box(
              fill: accent.lighten(90%),
              radius: 3pt,
              inset: (x: 4.5pt, y: 1.5pt),
              text(
                font: "JetBrainsMono NF",
                size: 6.2pt,
                weight: "medium",
                fill: accent.darken(15%),
                tag,
              ),
            )
          }
        ],
      )
      #v(3.5pt)
      #line(length: 100%, stroke: 0.4pt + card-border)
      #v(4pt)
    ]
    #body
  ],
)

// Compact 2-column key-value table
#let kv(rows, key-width: auto) = table(
  columns: (key-width, 1fr),
  stroke: (x, y) => if y > 0 { (top: 0.35pt + rgb("#efece6")) } else { none },
  inset: (x: 2pt, y: 2.8pt),
  align: (left + top, left + top),
  ..rows.flatten(),
)

// Visual diagram helpers for Page 2
#let arrow(accent: rgb("#4338ca")) = text(
  size: 9pt,
  weight: "bold",
  fill: accent,
)[→]

#let node(title, sub: none, accent: rgb("#4338ca"), fill: none) = box(
  fill: if fill != none { fill } else { accent.lighten(92%) },
  stroke: 0.7pt + accent.lighten(35%),
  radius: 3.5pt,
  inset: (x: 6pt, y: 4pt),
  align(center)[
    #text(size: 7.2pt, weight: "bold", fill: ink, title)
    #if sub != none [
      \ #text(font: "JetBrainsMono NF", size: 6.2pt, fill: ink-muted, sub)
    ]
  ],
)

#let section-banner(title, subtitle: none, accent: rgb("#4338ca")) = block(
  width: 100%,
  inset: (bottom: 3pt, top: 1pt),
  stroke: (bottom: 0.8pt + accent.lighten(45%)),
  grid(
    columns: (1fr, auto),
    align: (left + bottom, right + bottom),
    text(size: 9.5pt, weight: "bold", fill: accent.darken(15%), title),
    if subtitle != none { text(size: 7pt, fill: ink-muted, subtitle) },
  ),
)

// Main cheatsheet page setup
#let cheatsheet(
  title: "",
  subtitle: "",
  badge: "~/dotfiles",
  accent: rgb("#4338ca"),
  cols: 3,
  body,
) = {
  set page(
    paper: "a4",
    flipped: true,
    margin: (x: 9mm, top: 8mm, bottom: 8mm),
    fill: page-bg,
    footer: context [
      #set text(size: 6.5pt, fill: ink-faint)
      #grid(
        columns: (1fr, auto),
        [Search all keys: #text(font: "JetBrainsMono NF", fill: ink-muted)[Super+/] or #text(font: "JetBrainsMono NF", fill: ink-muted)[cheat WORDS]],
        [Page #counter(page).display("1 / 1", both: true)],
      )
    ],
  )

  set text(
    font: "Inter",
    size: 7.4pt,
    fill: ink,
    hyphenate: false,
  )

  show raw: set text(
    font: "JetBrainsMono NF",
    size: 6.9pt,
  )

  set par(
    leading: 0.52em,
    spacing: 0.45em,
  )

  set list(
    indent: 2pt,
    body-indent: 4pt,
    spacing: 3pt,
    marker: text(fill: accent, weight: "bold")[•],
  )

  set enum(
    indent: 2pt,
    body-indent: 4pt,
    spacing: 3pt,
  )

  // Top Header
  block(
    width: 100%,
    inset: (bottom: 5pt),
    stroke: (bottom: 1.2pt + accent),
    grid(
      columns: (1fr, auto),
      align: (left + bottom, right + bottom),
      [
        #text(size: 14.5pt, weight: "bold", fill: ink, tracking: -0.3pt, title)
        #h(8pt)
        #text(size: 8pt, fill: ink-muted, subtitle)
      ],
      [
        #box(
          fill: accent.lighten(90%),
          stroke: 0.5pt + accent.lighten(55%),
          radius: 3.5pt,
          inset: (x: 6pt, y: 2.5pt),
          text(
            font: "JetBrainsMono NF",
            size: 7pt,
            weight: "semibold",
            fill: accent.darken(15%),
            badge,
          ),
        )
      ],
    ),
  )

  v(4pt)

  if cols > 1 {
    columns(cols, gutter: 7pt, body)
  } else {
    body
  }
}
