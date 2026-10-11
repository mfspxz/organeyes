# H-14: Run secret and dependency checks

- **Workstream:** H — Integration and release
- **Order:** H-14
- **Prerequisites:** H-12

## Objective
Run the secret-scrub gate and a dependency audit; require no leaked secrets and no known-critical advisories (or documented exceptions).

## Writable paths
- `.`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
~/workspace/bin/secret-scrub.py 2>&1 | tail -3; cargo audit 2>&1 | tail -3 || echo "audit unavailable, recorded"
```
Must: Secret-scrub passes; audit output recorded with no unaddressed criticals.

## Receipt
- both outputs in receipt
