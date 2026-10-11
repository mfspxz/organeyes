# F-13: Test malformed record handling

- **Workstream:** F — Finding ledger
- **Order:** F-13
- **Prerequisites:** F-06

## Objective
Appending or verifying a chain containing a malformed JSON line must produce a diagnostic with the line number, never a panic.

## Writable paths
- `src/finding_log.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::malformed 2>&1 | tail -3
```
Must: Malformed test passes: bad line reported with line number, no panic.

## Receipt
- `cargo test` output in receipt
