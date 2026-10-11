# C-11: Implement articulation-point projection

- **Workstream:** C — Graph analytics
- **Order:** C-11
- **Prerequisites:** C-01

## Objective
Project the directed graph to undirected per the documented rule and compute articulation points (nodes whose removal disconnects the graph).

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::articulation 2>&1 | tail -3
```
Must: Articulation tests pass: barbell fixture reports exactly the bridge node.

## Receipt
- `cargo test` output in receipt
