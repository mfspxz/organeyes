# D-09: Implement chains command

- **Workstream:** D — CLI and evidence queries
- **Order:** D-09
- **Prerequisites:** C-17

## Objective
Implement `organeyes chains` printing ranked leverage chains (C-17) with the nodes, edges, and scores that justify each ranking.

## Writable paths
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- chains --top 3 --nodes fixtures/agency/nodes.jsonl --edges fixtures/agency/edges.jsonl 2>&1 | head -10
```
Must: Chains exits 0 and prints 3 chains with scores and member nodes.

## Receipt
- command output in receipt
