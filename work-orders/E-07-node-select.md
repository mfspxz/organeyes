# E-07: Implement node selection

- **Workstream:** E — HTML board
- **Order:** E-07
- **Prerequisites:** E-04

## Objective
Clicking a node selects it (highlight + details panel) and clicking empty space deselects; selection state is exposed for E-08.

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -c "select" src/board.rs
```
Must: Selection logic exists with select and deselect paths.

## Receipt
- snippet in receipt
