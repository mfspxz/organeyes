# F-08: Detect modified records

- **Workstream:** F — Finding ledger
- **Order:** F-08
- **Prerequisites:** F-07

## Objective
Flipping one byte in a stored record must make verify() fail at exactly that record's index.

## Writable paths
- `src/finding_log.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::tamper_modify 2>&1 | tail -3
```
Must: Tamper test passes: modified record detected at its exact index.

## Receipt
- `cargo test` output in receipt
