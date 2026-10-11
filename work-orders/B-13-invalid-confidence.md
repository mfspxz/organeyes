# B-13: Reject invalid confidence values

- **Workstream:** B — Typed store
- **Order:** B-13
- **Prerequisites:** B-07, B-04

## Objective
Any confidence outside the six levels must be rejected at parse time in strict mode, with the offending value quoted in the diagnostic.

## Writable paths
- `src/store.rs`
- `tests/store_errors.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test store_errors bad_confidence 2>&1 | tail -3
```
Must: Invalid-confidence test passes against fixtures/malformed/bad-confidence.jsonl.

## Receipt
- `cargo test` output in receipt
