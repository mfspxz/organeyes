# B-09: Attach line numbers to parsing errors

- **Workstream:** B — Typed store
- **Order:** B-09
- **Prerequisites:** B-07, B-08

## Objective
Ensure every ingest diagnostic carries the 1-based source line number and the record's id when present, per A-16, so malformed fixtures point at the exact line.

## Writable paths
- `src/store.rs`
- `tests/store_errors.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test store_errors 2>&1 | tail -3
```
Must: Error tests pass: a bad line 7 in a fixture reports line=7 in the diagnostic.

## Receipt
- `cargo test` output in receipt
