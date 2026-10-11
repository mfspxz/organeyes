# F-11: Test three-record valid chain

- **Workstream:** F — Finding ledger
- **Order:** F-11
- **Prerequisites:** F-06

## Objective
End-to-end: create a temp chain, append three findings, verify Ok, and confirm the file's records match the in-memory ones.

## Writable paths
- `src/finding_log.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::three_record 2>&1 | tail -3
```
Must: Three-record test passes end-to-end on a temp chain file.

## Receipt
- `cargo test` output in receipt
