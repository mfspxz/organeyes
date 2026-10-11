# B-18: Test Unicode and escaped strings

- **Workstream:** B — Typed store
- **Order:** B-18
- **Prerequisites:** B-07, B-08

## Objective
Labels and fields containing Unicode, quotes, backslashes, and newlines must survive ingest and serialize back identically.

## Writable paths
- `src/store.rs`
- `tests/store_unicode.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test store_unicode 2>&1 | tail -3
```
Must: Unicode round-trip tests pass, including escaped quotes and emoji labels.

## Receipt
- `cargo test` output in receipt
