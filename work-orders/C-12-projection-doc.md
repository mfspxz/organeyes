# C-12: Document directed-to-undirected projection

- **Workstream:** C — Graph analytics
- **Order:** C-12
- **Prerequisites:** C-11

## Objective
Write the one-page doc stating exactly how directed multi-edges collapse to undirected edges for articulation analysis, with the information-loss caveat.

## Writable paths
- `docs/contracts/projection.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
test -s docs/contracts/projection.md && grep -qi "caveat\|loss" docs/contracts/projection.md
```
Must: projection.md exists and names what the projection discards.

## Receipt
- projection.md in receipt
