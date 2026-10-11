# H-10: Run formatter

- **Workstream:** H — Integration and release
- **Order:** H-10
- **Prerequisites:** none

## Objective
Run `cargo fmt --all` and confirm the tree is format-clean (no diff after running).

## Writable paths
- `src/`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo fmt --all && git diff --quiet -- src/ && echo FMT_CLEAN
```
Must: Formatter runs and leaves no diff: tree is format-clean.

## Receipt
- FMT_CLEAN marker in receipt
