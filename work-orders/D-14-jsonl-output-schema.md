# D-14: Define JSONL output schema

- **Workstream:** D — CLI and evidence queries
- **Order:** D-14
- **Prerequisites:** A-09

## Objective
Freeze the JSONL schema every command emits with --format jsonl (field names, types, one object per line) in a schema doc, and make one command conform.

## Writable paths
- `docs/schema/cli-jsonl.md`
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- layers --format jsonl --nodes fixtures/agency/nodes.jsonl --edges fixtures/agency/edges.jsonl 2>&1 | python3 -c "import json,sys; [json.loads(l) for l in sys.stdin]; print('valid jsonl')"
```
Must: Output parses as one JSON object per line and matches the schema doc.

## Receipt
- schema doc + sample output in receipt
