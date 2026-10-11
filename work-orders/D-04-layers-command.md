# D-04: Implement layers command

- **Workstream:** D — CLI and evidence queries
- **Order:** D-04
- **Prerequisites:** B-20

## Objective
Implement `organeyes layers` printing per-layer node/edge counts and the layer enum's serialization strings.

## Writable paths
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- layers --nodes fixtures/agency/nodes.jsonl --edges fixtures/agency/edges.jsonl 2>&1 | grep -c HUMAN
```
Must: Layers exits 0 and the output contains all four layer names.

## Receipt
- command output in receipt
