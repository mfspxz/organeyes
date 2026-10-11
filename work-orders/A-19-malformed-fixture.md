# A-19: Create malformed-input fixture

- **Workstream:** A — Repository and contracts
- **Order:** A-19
- **Prerequisites:** A-17

## Objective
Build a corpus of malformed JSONL inputs (bad JSON, missing fields, bad enums, dup IDs, dangling endpoints) so B-09..B-14 and H-15 have adversarial material.

## Writable paths
- `fixtures/malformed/`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
ls fixtures/malformed/*.jsonl | wc -l
```
Must: At least 8 malformed fixture files exist, each exercising a distinct failure mode named in its filename.

## Receipt
- file list + sha256sums in receipt
