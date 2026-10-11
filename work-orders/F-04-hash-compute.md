# F-04: Implement hash computation

- **Workstream:** F — Finding ledger
- **Order:** F-04
- **Prerequisites:** F-03

## Objective
Implement SHA-256 over the canonical bytes (no hand-rolled crypto — use the sha2 crate) and store as lowercase hex.

## Writable paths
- `src/finding_log.rs`
- `Cargo.toml`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::hash 2>&1 | tail -3
```
Must: Hash tests pass: digest matches `sha256sum` of the canonical bytes for a fixture record.

## Receipt
- `cargo test` output in receipt
