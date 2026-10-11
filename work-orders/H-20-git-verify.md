# H-20: Verify final Git status and commit history

- **Workstream:** H — Integration and release
- **Order:** H-20
- **Prerequisites:** H-19

## Objective
Confirm the tree is clean, the commit is on top of the A-01 baseline HEAD (or baseline captured the divergence), and no history was rewritten.

## Writable paths
- `.git/`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
git status --porcelain | wc -l && git log --oneline -3
```
Must: Status is clean (0 modified) and the last 3 commits are shown with no rewrites.

## Receipt
- log output in receipt
