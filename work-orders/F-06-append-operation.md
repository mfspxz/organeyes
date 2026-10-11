# F-06: Implement append operation

- **Workstream:** F — Finding ledger
- **Order:** F-06
- **Prerequisites:** F-03, F-04, F-05

## Objective
Implement atomic append (write temp + rename) that assigns the next seq, computes the hash, and links prev_hash — never mutating existing records.

## Writable paths
- `src/finding_log.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::append 2>&1 | tail -3
```
Must: Append tests pass: three appends yield seq 1..3 with correct linkage.

## Receipt
- `cargo test` output in receipt
