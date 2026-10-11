# C-13: Test disconnected components

- **Workstream:** C — Graph analytics
- **Order:** C-13
- **Prerequisites:** C-03

## Objective
Analytics over a graph with two disconnected components must handle each component independently without cross-contamination.

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::disconnected 2>&1 | tail -3
```
Must: Disconnected-component tests pass: reachability and paths stay within components.

## Receipt
- `cargo test` output in receipt
