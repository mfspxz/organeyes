# D-17: Add golden-output tests

- **Workstream:** D — CLI and evidence queries
- **Order:** D-17
- **Prerequisites:** D-02

## Objective
Capture golden stdout for ingest/query/layers/leverage on the agency fixture and assert byte-equality in tests, so output regressions are caught.

## Writable paths
- `tests/cli_golden.rs`
- `tests/golden/`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test cli_golden 2>&1 | tail -3
```
Must: Golden tests pass: current output matches the committed golden files byte-for-byte.

## Receipt
- `cargo test` output in receipt
