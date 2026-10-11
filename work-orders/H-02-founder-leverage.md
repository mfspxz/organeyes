# H-02: Generate founder leverage-chain evidence where supported

- **Workstream:** H — Integration and release
- **Order:** H-02
- **Prerequisites:** D-09

## Objective
Run the leverage-chain analysis against the agency graph and emit the founder leverage-chain evidence file, or an explicit 'insufficient data' statement with the missing inputs named.

## Writable paths
- `docs/evidence/founder-leverage.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
test -s docs/evidence/founder-leverage.md
```
Must: founder-leverage.md exists with chains or a named-data-gap statement.

## Receipt
- evidence file in receipt
