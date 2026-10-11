# C-16: Implement per-layer failure analysis

- **Workstream:** C — Graph analytics
- **Order:** C-16
- **Prerequisites:** C-04, C-07

## Objective
For each of the four layers, compute the subgraph restricted to that layer and report its articulation points and disconnected pairs — the 'what breaks if this layer fails' view.

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::layer_failure 2>&1 | tail -3
```
Must: Layer-failure tests pass: removing the HUMAN layer's top articulation node is detected.

## Receipt
- `cargo test` output in receipt
