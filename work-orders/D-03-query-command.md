# D-03: Implement query command

- **Workstream:** D — CLI and evidence queries
- **Order:** D-03
- **Prerequisites:** C-07

## Objective
Implement `organeyes query <entity>` resolving a name/ID to a node and printing its neighborhood summary (label, layer, confidence, degree).

## Writable paths
- `src/main.rs`
- `src/query.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
L=$(python3 -c "import json; print(json.loads(open('fixtures/agency/nodes.jsonl').readline())['label'])"); cargo run --quiet -- query --nodes fixtures/agency/nodes.jsonl --edges fixtures/agency/edges.jsonl "$L" 2>&1 | head -5
```
Must: Query exits 0 and prints the node's label, layer, and confidence.

## Receipt
- command output in receipt
