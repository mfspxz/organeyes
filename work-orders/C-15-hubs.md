# C-15: Test high-degree hubs

- **Workstream:** C — Graph analytics
- **Order:** C-15
- **Prerequisites:** C-08

## Objective
A star fixture with one 50-edge hub must compute without performance collapse and rank the hub top in betweenness.

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::hub -- --nocapture 2>&1 | tail -3
```
Must: Hub test passes and completes in under 1s on the 51-node star.

## Receipt
- `cargo test` output + timing in receipt
