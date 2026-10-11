# C-20: Verify three analytics outputs independently

- **Workstream:** C — Graph analytics
- **Order:** C-20
- **Prerequisites:** C-10

## Objective
Recompute betweenness, shortest paths, and articulation on the known-answer fixture with an independent method (a second implementation or scripted check) and require exact agreement.

## Writable paths
- `tests/analytics_verify.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test analytics_verify 2>&1 | tail -3
```
Must: Independent-verification tests pass: all three analytics agree with expected.json.

## Receipt
- `cargo test` output in receipt
