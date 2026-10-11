# E-05: Render labeled relationships

- **Workstream:** E — HTML board
- **Order:** E-05
- **Prerequisites:** E-04

## Objective
Render every edge as a labeled connector between its endpoint nodes, with the relationship label legible at default zoom.

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib board::edges 2>&1 | tail -3
```
Must: Edge-render tests pass: one labeled connector per graph edge.

## Receipt
- `cargo test` output in receipt
