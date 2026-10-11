# C-06: Test equal-length path tie-breaking

- **Workstream:** C — Graph analytics
- **Order:** C-06
- **Prerequisites:** C-04

## Objective
When two shortest paths tie, the implementation must pick deterministically (documented rule, e.g. lexicographically smallest node-id sequence).

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::tiebreak 2>&1 | tail -3
```
Must: Tie-break test passes: diamond fixture always returns the same of the two 2-hop paths.

## Receipt
- `cargo test` output in receipt
