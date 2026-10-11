# B-07: Implement node JSONL parser

- **Workstream:** B — Typed store
- **Order:** B-07
- **Prerequisites:** B-01, B-05

## Objective
Implement streaming node JSONL ingestion per docs/schema/seed-jsonl.md: parse, validate, and collect nodes with per-record error recovery (one bad line never kills the file).

## Writable paths
- `src/store.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::ingest_nodes 2>&1 | tail -3
```
Must: Ingest tests pass on fixtures/known-answer/nodes.jsonl: correct count, bad line isolated.

## Receipt
- `cargo test` output in receipt
