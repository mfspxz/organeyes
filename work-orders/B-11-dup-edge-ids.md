# B-11: Reject duplicate edge IDs

- **Workstream:** B — Typed store
- **Order:** B-11
- **Prerequisites:** B-08

## Objective
Ingest must reject the second occurrence of a duplicate edge ID with a diagnostic naming the id and both line numbers.

## Writable paths
- `src/store.rs`
- `tests/store_errors.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test store_errors dup_edge 2>&1 | tail -3
```
Must: Duplicate-edge test passes against fixtures/malformed/dup-edge-ids.jsonl.

## Receipt
- `cargo test` output in receipt
