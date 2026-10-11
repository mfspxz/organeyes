# C-14: Test isolated vertices

- **Workstream:** C — Graph analytics
- **Order:** C-14
- **Prerequisites:** C-01

## Objective
Nodes with zero edges must not break centrality, neighborhoods, or articulation computations (betweenness 0, neighborhood = self).

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::isolated 2>&1 | tail -3
```
Must: Isolated-vertex tests pass with no panics and betweenness exactly 0.

## Receipt
- `cargo test` output in receipt
