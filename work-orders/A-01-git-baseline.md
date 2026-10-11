# A-01: Record baseline Git status and preserve pre-existing changes

- **Workstream:** A — Repository and contracts
- **Order:** A-01
- **Prerequisites:** none

## Objective
Capture the repository's exact Git state (status, diff, stash list, HEAD) before any lane writes a byte, so pre-existing uncommitted work is preserved and never destroyed by a lane's operations.

## Writable paths
- `docs/baseline/git-status.txt`
- `docs/baseline/working-diff.patch`
- `docs/baseline/stash-list.txt`
- `docs/baseline/HEAD.txt`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
mkdir -p docs/baseline && git status --porcelain > docs/baseline/git-status.txt && git rev-parse HEAD > docs/baseline/HEAD.txt && git stash list > docs/baseline/stash-list.txt && (git diff --quiet || git diff > docs/baseline/working-diff.patch)
```
Must: All four baseline files exist and git-status.txt matches a fresh `git status --porcelain` byte-for-byte.

## Receipt
- docs/baseline/* with sha256sums recorded in the lane receipt
