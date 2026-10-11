# F-03: Implement canonical serialization

- **Workstream:** F — Finding ledger
- **Order:** F-03
- **Prerequisites:** F-02

## Objective
Implement byte-exact canonical JSON serialization for Finding (sorted keys, fixed float/string formats) so hashing is deterministic.

## Writable paths
- `src/finding_log.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::canonical 2>&1 | tail -3
```
Must: Canonical tests pass: two serializations of one finding are byte-identical.

## Receipt
- `cargo test` output in receipt
