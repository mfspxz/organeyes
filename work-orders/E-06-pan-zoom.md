# E-06: Implement pan and zoom

- **Workstream:** E — HTML board
- **Order:** E-06
- **Prerequisites:** E-04

## Objective
Implement mouse-drag pan and wheel zoom (with sane limits) that keep labels readable and never lose the graph off-canvas without a reset control.

## Writable paths
- `src/board.rs`
- `board.html`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -c "wheel\|pan" board.html || grep -c "wheel\|pan" src/board.rs
```
Must: Pan/zoom handlers exist in the generated board and a reset-view control is present.

## Receipt
- handler snippet in receipt
