# D-20: Verify competitor-to-product path against sourced edges

- **Workstream:** D — CLI and evidence queries
- **Order:** D-20
- **Prerequisites:** D-07, B-20

## Objective
Assert the known competitor→product path exists in the agency graph using only edges with confidence >= the documented threshold, printing each edge with its source.

## Writable paths
- `tests/competitor_path.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test competitor_path 2>&1 | tail -3
```
Must: Competitor-path test passes and every edge in the path cites its source.

## Receipt
- `cargo test` output in receipt
