# git and GitHub

## Daily loop
```
gs                         status
gd / git diff --staged     what changed / what the commit will hold
git add -p                 stage piece by piece (y n s q)
gc -m "fix: ..."           commit
git pull --rebase          catch up without a merge commit
git push                   (new branch: git push -u origin HEAD)
```
In Neovim: `Space g g` lazygit (`space` stage, `c` commit, `P` push, `p` pull, `?` keys), `]h` `[h` walk changes, `Space g a` stage a hunk, `Space g r` undo it, `Space g b` blame, `Space g v` every change side by side, `Space g H` history of this file.

Diffs open in delta: `n` / `N` jump to the next / previous file, `q` closes.

## Helpers (bash functions & aliases)
`gsync` fetch and rebase on the remote · `gfixup` fixup commit for a picked commit · `gria` rebase from a picked commit with fixups squashed · `gamend` (alias) amend, same message · `grecent` branches by date · `ggone` delete branches whose remote is gone (asks).

## Branches
| Command | What |
|---|---|
| `git switch -c NAME` | new branch from here |
| `git switch -` | previous branch |
| `git branch -vv` | branches with their remote and ahead / behind |
| `git worktree add ../NAME BRANCH` | second checkout beside this one; no stashing |
| `git rebase main` | replay this branch on top of main |
| `git rebase -i HEAD~3` | squash, reword, reorder the last 3 commits |

## Looking back
| Command | What |
|---|---|
| `git log --oneline --graph --all` | every branch as a graph |
| `git log -p FILE` | one file's history with diffs |
| `git log -S WORD` | commits that added or removed WORD |
| `git blame -L 10,20 FILE` | who changed lines 10-20 |
| `git show HASH:path/file` | a file as it was in that commit |
| `git bisect start`, `git bisect bad`, `git bisect good HASH` | binary search for the commit that broke it; `git bisect reset` ends |

## Undo
| Situation | Command |
|---|---|
| edits in a file, not staged | `git restore FILE` |
| staged by mistake | `git restore --staged FILE` |
| forgot a file in the last commit (not pushed) | `git add FILE && git commit --amend --no-edit` |
| last commit was wrong (not pushed) | `git reset --soft HEAD~1` (changes stay staged) |
| commit already pushed | `git revert HASH` (new commit that undoes it) |
| park everything for later | `git stash -u`, then `git stash pop` |
| lost a commit or a branch | `git reflog`, then `git switch -c rescue HASH` |

## GitHub (gh)
| Command | What |
|---|---|
| `gh auth status` | logged in? |
| `gh repo create NAME --private --source . --push` | new repo from this folder |
| `gh repo clone OWNER/REPO` | clone |
| `gh browse` / `gh browse FILE:12` | repo page / that line |
| `gh pr create --fill` | pull request, title and body from the commits |
| `gh pr list` / `gh pr checkout 12` / `gh pr diff` | list / check out / read one |
| `gh pr checks --watch` | CI, live |
| `gh pr merge --squash --delete-branch` | merge and clean up |
| `gh run list` / `gh run view --log-failed` | CI runs / failing lines only |
| `gh issue list` / `gh issue create` | issues |
| `gh release create v1.0 --generate-notes` | release |

## Commit messages
`type: what changed`, types `feat fix docs refactor test chore`. One idea per commit; `git add -p` makes that easy.
