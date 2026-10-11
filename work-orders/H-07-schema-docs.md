# H-07: Document schema and confidence semantics

- **Workstream:** H — Integration and release
- **Order:** H-07
- **Prerequisites:** A-09, A-13

## Objective
Write SCHEMA.md covering the seed JSONL fields, the six confidence levels' meanings, and the layer definitions — the human companion to docs/schema/.

## Writable paths
- `docs/SCHEMA.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
test -s docs/SCHEMA.md && grep -qi "confidence" docs/SCHEMA.md
```
Must: SCHEMA.md exists and explains every confidence level.

## Receipt
- doc in receipt
