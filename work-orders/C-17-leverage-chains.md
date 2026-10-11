# C-17: Implement leverage-chain traversal

- **Workstream:** C — Graph analytics
- **Order:** C-17
- **Prerequisites:** C-08, C-07

## Objective
Implement chains that follow high-betweenness nodes linked by directed paths — the ranked 'pressure paths' the Leverage view consumes.

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::leverage_chains 2>&1 | tail -3
```
Must: Leverage-chain tests pass: top chain on the known-answer fixture matches expected.json.

## Receipt
- `cargo test` output in receipt
