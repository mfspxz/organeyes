# A-09: Document current seed JSONL schema

- **Workstream:** A — Repository and contracts
- **Order:** A-09
- **Prerequisites:** A-04

## Objective
Read the seed nodes.jsonl/edges.jsonl (or orgmap.db.json) actually present in the repo and document every field, its type, and whether it is required — this becomes the ingest contract for B-07/B-08.

## Writable paths
- `docs/schema/seed-jsonl.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
python3 -c "import json; rows=[json.loads(l) for l in open('orgmap.db.json')][:1] if open('orgmap.db.json').read(1) else []; print('sample keys:', list(rows[0].keys()) if rows else 'EMPTY')" | tee docs/schema/seed-jsonl.md
```
Must: seed-jsonl.md names every top-level field seen in the seed file with its JSON type.

## Receipt
- seed-jsonl.md + seed file sha256 in receipt
