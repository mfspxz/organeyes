# B-10: Reject duplicate node IDs

- **Workstream:** B — Typed store
- **Order:** B-10
- **Prerequisites:** B-07

## Objective
Ingest must reject the second occurrence of a duplicate node ID with a diagnostic naming the id and both line numbers.

## Writable paths
- `src/store.rs`
- `tests/store_errors.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test store_errors dup_node 2>&1 | tail -3
```
Must: Duplicate-node test passes against fixtures/malformed/dup-node-ids.jsonl.

## Receipt
- `cargo test` output in receipt
