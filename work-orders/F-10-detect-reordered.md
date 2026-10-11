# F-10: Detect reordered records

- **Workstream:** F — Finding ledger
- **Order:** F-10
- **Prerequisites:** F-07

## Objective
Swapping two records must make verify() fail via seq or prev_hash mismatch.

## Writable paths
- `src/finding_log.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::tamper_reorder 2>&1 | tail -3
```
Must: Reorder test passes: swapped records are detected.

## Receipt
- `cargo test` output in receipt
