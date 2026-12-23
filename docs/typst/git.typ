#import "template.typ": *

#let accent = rgb("#be123c")

#show: cheatsheet.with(
  title: "Git & GitHub",
  subtitle: "Daily loop · bash helpers · branches · undo · gh CLI",
  badge: "git + gh",
  accent: accent,
  cols: 1,
)

#columns(3, gutter: 7pt)[

#card(title: "Daily Loop", tag: "workflow", accent: accent)[
  #kv((
    ([#cmd("gs")], [`git status`]),
    ([#cmd("gd")], [`git diff` (unstaged changes)]),
    ([#cmd("git diff --staged")], [What the next commit will hold]),
    ([#cmd("git add -p")], [Stage hunk by hunk (`y` `n` `s` `q`)]),
    ([#cmd("gc -m \"fix: ...\"")], [Commit (`type: what changed`)]),
    ([#cmd("git pull --rebase")], [Catch up without a merge commit]),
    ([#cmd("git push")], [Push (`git push -u origin HEAD` for new branch)]),
  ))
  #v(3pt)
  #tip(accent: accent)[
    *In Neovim:* #k("Space g g") lazygit (`Space` stage, `c` commit, `P` push, `p` pull, `?` keys). #k("]h") / #k("[h") walk hunks, #k("Space g a") stage, #k("Space g r") reset, #k("Space g b") blame, #k("Space g v") all changes side by side. In a delta diff #k("n") / #k("N") jump between files.
  ]
]

#card(title: "Bash Helpers", tag: "functions", accent: accent)[
  #kv((
    ([#cmd("gsync")], [Fetch and rebase on the remote]),
    ([#cmd("gfixup")], [Create a fixup commit for a picked commit]),
    ([#cmd("gria")], [Interactive rebase from picked commit, autosquashing fixups]),
    ([#cmd("gamend")], [Amend last commit keeping the same message]),
    ([#cmd("grecent")], [List branches sorted by commit date]),
    ([#cmd("ggone")], [Delete local branches whose remote is gone (asks)]),
  ))
]

#colbreak()

#card(title: "Branches & Worktrees", tag: "branching", accent: accent)[
  #kv((
    ([#cmd("git switch -c NAME")], [Create and switch to a new branch]),
    ([#cmd("git switch -")], [Switch back to the previous branch]),
    ([#cmd("git branch -vv")], [Show branches, remotes, and ahead/behind counts]),
    ([#cmd("git worktree add ../NAME BR")], [Second checkout beside this one; no stashing]),
    ([#cmd("git rebase main")], [Replay current branch on top of `main`]),
    ([#cmd("git rebase -i HEAD~3")], [Squash, reword, or reorder the last 3 commits]),
  ))
]

#card(title: "Looking Back (History)", tag: "inspect", accent: accent)[
  #kv((
    ([#cmd("git log --oneline --graph --all")], [Every branch as a compact graph]),
    ([#cmd("git log -p FILE")], [One file's history with full diffs]),
    ([#cmd("git log -S WORD")], [Commits that added or removed `WORD`]),
    ([#cmd("git blame -L 10,20 FILE")], [Who last changed lines 10–20]),
    ([#cmd("git show HASH:path/file")], [Inspect a file as it was in that commit]),
    ([#cmd("git bisect start")], [Binary search for a bug (`bad`, `good HASH`, `reset`)]),
  ))
]

#card(title: "Commit Messages", tag: "convention", accent: accent)[
  Format: #cmd("type: what changed") — one idea per commit (`git add -p` helps).
  Types: #cmd("feat") #cmd("fix") #cmd("docs") #cmd("refactor") #cmd("test") #cmd("chore")
]

#colbreak()

#card(title: "Undo & Rescue", tag: "recovery", accent: accent)[
  #kv((
    ([#cmd("git restore FILE")], [Discard unstaged edits in `FILE`]),
    ([#cmd("git restore --staged FILE")], [Unstage a file (keeps working edits)]),
    ([#cmd("git commit --amend --no-edit")], [Add staged file to last commit]),
    ([#cmd("git reset --soft HEAD~1")], [Undo last commit, keep staged]),
    ([#cmd("git revert HASH")], [New commit undoing a pushed commit]),
    ([#cmd("git stash -u") / #cmd("pop")], [Park all changes / restore them]),
    ([#cmd("git reflog")], [Find lost commit → `git switch -c rescue HASH`]),
  ))
]

#card(title: "GitHub CLI (gh)", tag: "gh", accent: accent)[
  #kv((
    ([#cmd("gh auth status")], [Check authentication status]),
    ([#cmd("gh repo create NAME --private")], [Create private repo (`--source . --push`)]),
    ([#cmd("gh repo clone OWNER/REPO")], [Clone a repository]),
    ([#cmd("gh browse") / #cmd("FILE:12")], [Open repo or line in browser]),
    ([#cmd("gh pr create --fill")], [Open PR from commits]),
    ([#cmd("gh pr list") / #cmd("checkout 12") / #cmd("diff")], [List PRs / check out / diff]),
    ([#cmd("gh pr checks --watch")], [Watch CI checks live]),
    ([#cmd("gh pr merge --squash --delete-branch")], [Squash-merge & delete branch]),
    ([#cmd("gh run list") / #cmd("view --log-failed")], [CI runs / failing logs only]),
    ([#cmd("gh issue list") / #cmd("create")], [List or create issues]),
    ([#cmd("gh release create v1.0")], [Tag & publish release (`--generate-notes`)]),
  ))
]
] // end Page 1 columns

#pagebreak()

#section-banner("Visual Aids & Fluid Git Workflow", subtitle: "The 4 Git zones · undo paths · clean rebase + lazygit + gh CLI", accent: accent)
#v(4pt)

#card(title: "Visual Map: The 4 Git Zones & Exact Undo Paths", tag: "mental model", accent: accent)[
  #align(center)[
    #grid(
      columns: (1fr, auto, 1fr, auto, 1fr, auto, 1fr),
      gutter: 5pt,
      align: center + horizon,
      node("Working Tree", sub: "unstaged edits", accent: rgb("#b45309")),
      [
        #text(size: 6pt, fill: accent, weight: "bold")[`git add -p`]\
        #arrow(accent: accent)\
        #text(size: 6pt, fill: ink-muted)[← `git restore`]
      ],
      node("Staging (Index)", sub: "next commit", accent: rgb("#0f766e")),
      [
        #text(size: 6pt, fill: accent, weight: "bold")[`gc -m "..."`]\
        #arrow(accent: accent)\
        #text(size: 6pt, fill: ink-muted)[← `restore --staged`]
      ],
      node("Local Repo", sub: "committed", accent: rgb("#4338ca")),
      [
        #text(size: 6pt, fill: accent, weight: "bold")[`git push`]\
        #arrow(accent: accent)\
        #text(size: 6pt, fill: ink-muted)[← `git revert HASH`]
      ],
      node("Remote (GitHub)", sub: "shared history", accent: accent),
    )
  ]
  #v(3pt)
  #align(center)[
    #text(size: 7pt, fill: ink-muted)[
      Undo last *unpushed* commit keeping staged files: #cmd("git reset --soft HEAD~1") · Lost something? #cmd("git reflog") remembers every HEAD for 30+ days.
    ]
  ]
]

#v(2pt)

#columns(2, gutter: 8pt)[
  #card(title: "Visual Map: Clean History with gfixup & gria", tag: "rebase", accent: accent)[
    #box(
      width: 100%, fill: rgb("#f3efe8"), stroke: 0.6pt + card-border, radius: 3.5pt, inset: 6pt,
      [
        #text(font: "JetBrainsMono NF", size: 6.8pt)[
          `main:     A ── B` \
          `feature:        \── C (feat) ── D (fixup! C)` \
          `after gria:     \── C' (clean single commit)`
        ]
      ],
    )
    #v(3pt)
    - Found a typo in an earlier commit? Stage it, run #cmd("gfixup") (pick the target commit), then #cmd("gria") to squash all fixups cleanly before pushing.
    - Need to check `main` mid-work without stashing? #cmd("git worktree add ../hotfix main").
  ]
  #colbreak()
  #card(title: "Fluid Zero-Mouse Loop: Edit → Lazygit → PR → Merge", tag: "lazygit + gh", accent: accent)[
    + In Neovim: #k("Space+g") #k("g") opens *lazygit* → #k("Space") stages hunks, #k("c") commits, #k("P") pushes, #k("q") closes.
    + In shell (or #k("Alt+l") tmux pane): #cmd("gh pr create --fill") opens the PR from your commit messages.
    + Watch CI without opening a browser: #cmd("gh pr checks --watch").
    + Merge & clean up branch in one command: #cmd("gh pr merge --squash --delete-branch").
  ]
]
