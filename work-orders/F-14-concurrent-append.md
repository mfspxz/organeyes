# F-14: Test concurrent append safety for the supported deployment model

- **Workstream:** F — Finding ledger
- **Order:** F-14
- **Prerequisites:** F-06

## Objective
Document the deployment model (single-writer) and prove concurrent appends from threads either serialize safely via file locking or fail loudly — never interleave bytes.

## Writable paths
- `src/finding_log.rs`
- `docs/contracts/ledger-concurrency.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::concurrent 2>&1 | tail -3
```
Must: Concurrency test passes: N threaded appends yield N intact records or clean errors.

## Receipt
- `cargo test` output + concurrency doc in receipt
