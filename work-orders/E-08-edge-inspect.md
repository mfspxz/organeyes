# E-08: Implement relationship inspection

- **Workstream:** E — HTML board
- **Order:** E-08
- **Prerequisites:** E-05, E-07

## Objective
Selecting an edge (or a node then its edge list) shows from/to, relationship, confidence, and every source with its URI.

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -c "source" src/board.rs
```
Must: Inspection panel renders edge endpoints, relationship, confidence, and source URIs.

## Receipt
- snippet in receipt
