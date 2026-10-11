# F-12: Test tampered temporary chain

- **Workstream:** F — Finding ledger
- **Order:** F-12
- **Prerequisites:** F-07

## Objective
End-to-end on a temp chain: append three, tamper the middle record on disk, assert verify reports index 2.

## Writable paths
- `src/finding_log.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::tampered_e2e 2>&1 | tail -3
```
Must: Tampered-chain test passes: verify pinpoints the tampered index.

## Receipt
- `cargo test` output in receipt
