# C-08: Implement directed betweenness centrality

- **Workstream:** C — Graph analytics
- **Order:** C-08
- **Prerequisites:** C-04

## Objective
Implement Brandes' algorithm for directed betweenness over the full graph, excluding endpoints per the documented convention.

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::betweenness 2>&1 | tail -3
```
Must: Betweenness tests pass on a small directed fixture against hand-computed scores.

## Receipt
- `cargo test` output in receipt
