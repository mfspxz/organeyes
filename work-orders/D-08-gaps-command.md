# D-08: Implement gaps command

- **Workstream:** D — CLI and evidence queries
- **Order:** D-08
- **Prerequisites:** B-14

## Objective
Implement `organeyes gaps` listing missing-edge candidates: nodes/edges rejected for missing sources (B-14) and dangling references (B-12) collected during ingest.

## Writable paths
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- gaps --nodes fixtures/agency/nodes.jsonl --edges fixtures/agency/edges.jsonl 2>&1 | tail -3
```
Must: Gaps exits 0 and its count matches the ingest rejection log exactly.

## Receipt
- command output in receipt
