# D-05: Implement leverage command

- **Workstream:** D — CLI and evidence queries
- **Order:** D-05
- **Prerequisites:** C-17

## Objective
Implement `organeyes leverage` printing the top-N high-betweenness nodes with scores, each annotated with its computation method.

## Writable paths
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- leverage --top 5 --nodes fixtures/agency/nodes.jsonl --edges fixtures/agency/edges.jsonl 2>&1 | head -8
```
Must: Leverage exits 0 and prints 5 ranked nodes with numeric scores.

## Receipt
- command output in receipt
