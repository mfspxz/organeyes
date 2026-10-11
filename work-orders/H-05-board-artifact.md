# H-05: Generate board artifact

- **Workstream:** H — Integration and release
- **Order:** H-05
- **Prerequisites:** E-16

## Objective
Produce the final self-contained board.html for the agency graph via `organeyes board` and verify it loads with zero external requests.

## Writable paths
- `board.html`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- board --out board.html --nodes fixtures/agency/nodes.jsonl --edges fixtures/agency/edges.jsonl && test -s board.html
```
Must: board.html exists, is non-empty, and self-contained.

## Receipt
- board.html sha256 in receipt
