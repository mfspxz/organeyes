# B-17: Test empty graph ingestion

- **Workstream:** B — Typed store
- **Order:** B-17
- **Prerequisites:** B-07, B-08

## Objective
Ingesting zero nodes and zero edges must yield a valid empty graph, not an error, with all queries returning empty results.

## Writable paths
- `src/store.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::empty 2>&1 | tail -3
```
Must: Empty-ingest test passes: empty files produce an empty graph with no error.

## Receipt
- `cargo test` output in receipt
