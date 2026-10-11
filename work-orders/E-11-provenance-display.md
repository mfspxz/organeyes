# E-11: Display provenance and confidence

- **Workstream:** E — HTML board
- **Order:** E-11
- **Prerequisites:** E-04, B-03

## Objective
Every selected node shows its confidence level and full source list (title + URI + accessed); no node renders without provenance visible one click away.

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -c "confidence" src/board.rs
```
Must: Details panel includes confidence and per-source title/URI/accessed.

## Receipt
- snippet in receipt
