# F-09: Detect missing records

- **Workstream:** F — Finding ledger
- **Order:** F-09
- **Prerequisites:** F-07

## Objective
Deleting a record from the middle must make verify() fail (seq gap / broken link), not silently pass.

## Writable paths
- `src/finding_log.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::tamper_missing 2>&1 | tail -3
```
Must: Missing-record test passes: deletion is detected, not skipped.

## Receipt
- `cargo test` output in receipt
