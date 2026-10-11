# H-03: Generate HUMAN-layer failure analysis

- **Workstream:** H — Integration and release
- **Order:** H-03
- **Prerequisites:** D-06

## Objective
Run per-layer failure analysis and emit the HUMAN-layer report: articulation points, blast radii, and what breaks.

## Writable paths
- `docs/evidence/human-layer-failure.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
test -s docs/evidence/human-layer-failure.md && grep -qi "articulation" docs/evidence/human-layer-failure.md
```
Must: human-layer-failure.md names articulation points with blast radii.

## Receipt
- evidence file in receipt
