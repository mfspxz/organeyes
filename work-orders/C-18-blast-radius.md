# C-18: Implement blast-radius queries

- **Workstream:** C — Graph analytics
- **Order:** C-18
- **Prerequisites:** C-04

## Objective
Given a node, compute the forward reachable set (blast radius) and its size, for impact analysis.

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::blast_radius 2>&1 | tail -3
```
Must: Blast-radius tests pass: hand-verified forward sets match exactly.

## Receipt
- `cargo test` output in receipt
