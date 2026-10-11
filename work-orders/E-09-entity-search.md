# E-09: Implement entity search

- **Workstream:** E — HTML board
- **Order:** E-09
- **Prerequisites:** E-04

## Objective
Add a search box that filters/highlights nodes by label substring (case-insensitive) and jumps to the first match.

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -ci "search" src/board.rs
```
Must: A search input with live filtering exists in the board.

## Receipt
- snippet in receipt
