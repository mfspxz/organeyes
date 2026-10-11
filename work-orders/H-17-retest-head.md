# H-17: Re-run tests against integrated HEAD

- **Workstream:** H — Integration and release
- **Order:** H-17
- **Prerequisites:** H-12

## Objective
After all lanes merge, re-run the full suite once more on the integrated HEAD to catch merge-only breakage.

## Writable paths
- `src/`
- `tests/`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --all 2>&1 | grep -E "^test result" | tail -5
```
Must: All test-result lines show 0 failed on integrated HEAD.

## Receipt
- test result lines in receipt
