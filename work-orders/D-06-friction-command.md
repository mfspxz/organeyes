# D-06: Implement friction command

- **Workstream:** D — CLI and evidence queries
- **Order:** D-06
- **Prerequisites:** C-11, C-16

## Objective
Implement `organeyes friction` printing articulation points and per-layer failure pairs from C-11/C-16 with plain-language explanations.

## Writable paths
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- friction --nodes fixtures/agency/nodes.jsonl --edges fixtures/agency/edges.jsonl 2>&1 | head -8
```
Must: Friction exits 0 and names at least one articulation point.

## Receipt
- command output in receipt
