# F-07: Implement full-chain verification

- **Workstream:** F — Finding ledger
- **Order:** F-07
- **Prerequisites:** F-06

## Objective
Implement verify(): recompute every hash, check every prev_hash link and seq ordering, return Ok or the first broken index.

## Writable paths
- `src/finding_log.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::verify 2>&1 | tail -3
```
Must: Verify tests pass: a clean test chain verifies Ok.

## Receipt
- `cargo test` output in receipt
