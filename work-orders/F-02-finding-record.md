# F-02: Define finding record

- **Workstream:** F — Finding ledger
- **Order:** F-02
- **Prerequisites:** F-01

## Objective
Define the Finding struct (seq, ts, actor, claim, confidence, sources, prev_hash) per F-01, with constructor validation.

## Writable paths
- `src/finding_log.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib finding_log::record 2>&1 | tail -3
```
Must: Record tests pass: valid finding builds; missing claim rejected.

## Receipt
- `cargo test` output in receipt
