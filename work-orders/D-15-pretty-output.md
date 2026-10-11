# D-15: Implement pretty-output option

- **Workstream:** D — CLI and evidence queries
- **Order:** D-15
- **Prerequisites:** D-01

## Objective
Implement human-readable default output (tables/indent) distinct from --format jsonl, with a --pretty flag forcing it, so humans and machines each get a clean view.

## Writable paths
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- layers --pretty --nodes fixtures/agency/nodes.jsonl --edges fixtures/agency/edges.jsonl 2>&1 | head -6
```
Must: Pretty output exits 0, is not valid JSON, and contains the layer names.

## Receipt
- sample output in receipt
