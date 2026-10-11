# E-14: Test empty and large-label graphs

- **Workstream:** E — HTML board
- **Order:** E-14
- **Prerequisites:** E-04

## Objective
Boards for an empty graph and for 200-char labels must render without layout breakage or exceptions.

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib board::edge_cases 2>&1 | tail -3
```
Must: Edge-case tests pass: empty graph renders a placeholder; long labels are truncated/wrapped.

## Receipt
- `cargo test` output in receipt
