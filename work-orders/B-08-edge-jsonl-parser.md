# B-08: Implement edge JSONL parser

- **Workstream:** B — Typed store
- **Order:** B-08
- **Prerequisites:** B-02, B-03, B-06

## Objective
Implement streaming edge JSONL ingestion with the same error-recovery discipline as B-07, validating endpoints exist or recording dangling references per B-12.

## Writable paths
- `src/store.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::ingest_edges 2>&1 | tail -3
```
Must: Ingest tests pass on fixtures/known-answer/edges.jsonl: correct count, bad line isolated.

## Receipt
- `cargo test` output in receipt
