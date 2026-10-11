# C-04: Implement shortest directed path

- **Workstream:** C — Graph analytics
- **Order:** C-04
- **Prerequisites:** C-03

## Objective
Implement unweighted shortest directed path (BFS-based) returning the node sequence, or None when unreachable.

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::shortest_path 2>&1 | tail -3
```
Must: Shortest-path tests pass: known pair returns the hand-verified 3-hop path.

## Receipt
- `cargo test` output in receipt
