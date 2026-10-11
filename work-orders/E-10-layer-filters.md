# E-10: Implement layer filters

- **Workstream:** E — HTML board
- **Order:** E-10
- **Prerequisites:** E-04, E-03

## Objective
Add four toggle chips (one per layer) that show/hide that layer's nodes and their incident edges, per the E-03 colors.

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -ci "filter\|toggle" src/board.rs
```
Must: Four layer toggles exist and hide/show the matching nodes.

## Receipt
- snippet in receipt
