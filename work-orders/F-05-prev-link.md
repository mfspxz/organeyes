# F-05: Link each record to its predecessor

- **Workstream:** F — Finding ledger
- **Order:** F-05
- **Prerequisites:** F-02

## Objective
Every appended record embeds the previous record's hash (genesis uses the documented zero-hash), forming the chain.

## Writable paths
- `src/finding_log.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::link 2>&1 | tail -3
```
Must: Link tests pass: record N's prev_hash equals record N-1's hash; genesis uses zero-hash.

## Receipt
- `cargo test` output in receipt
