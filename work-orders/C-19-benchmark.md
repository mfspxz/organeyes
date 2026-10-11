# C-19: Benchmark the seeded graph

- **Workstream:** C — Graph analytics
- **Order:** C-19
- **Prerequisites:** B-20

## Objective
Time full analytics (betweenness + articulation + neighborhoods) over the agency fixture and record wall-clock and node/edge counts; fail if it exceeds the documented budget.

## Writable paths
- `src/analytics.rs`
- `docs/baseline/analytics-bench.txt`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --release --lib analytics::bench -- --nocapture 2>&1 | tail -5 | tee docs/baseline/analytics-bench.txt
```
Must: Bench completes and bench.txt records times under the 30s budget for the agency graph.

## Receipt
- bench.txt in receipt
