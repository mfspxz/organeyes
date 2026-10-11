# C-03: Implement breadth-first reachability

- **Workstream:** C — Graph analytics
- **Order:** C-03
- **Prerequisites:** C-02

## Objective
Implement BFS reachable-set from a start node following directed edges, returning nodes in BFS order.

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::bfs 2>&1 | tail -3
```
Must: BFS tests pass on the known-answer fixture, matching hand-computed reachable sets.

## Receipt
- `cargo test` output in receipt
