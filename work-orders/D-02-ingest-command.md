# D-02: Implement ingest command

- **Workstream:** D — CLI and evidence queries
- **Order:** D-02
- **Prerequisites:** B-20

## Objective
Implement `organeyes ingest --nodes N --edges E` loading both files through the B-07/B-08 pipeline into an in-memory (or file-backed) graph, printing counts.

## Writable paths
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- ingest --nodes fixtures/agency/nodes.jsonl --edges fixtures/agency/edges.jsonl 2>&1 | tail -2
```
Must: Ingest exits 0 and prints non-zero node and edge counts.

## Receipt
- command output in receipt
