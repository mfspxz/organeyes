# H-18: Review selective staging

- **Workstream:** H — Integration and release
- **Order:** H-18
- **Prerequisites:** H-17

## Objective
Stage changes selectively (`git add -p` style review): confirm no fixture, secret, or unrelated file is staged; record the staged file list.

## Writable paths
- `.git/index`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
git status --porcelain | tee /tmp/staged-review.txt; wc -l /tmp/staged-review.txt
```
Must: Staged set reviewed; no secrets, fixtures-as-source, or unrelated files included.

## Receipt
- staged list in receipt
