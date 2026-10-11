# H-11: Run complete test suite

- **Workstream:** H — Integration and release
- **Order:** H-11
- **Prerequisites:** none

## Objective
Run the entire test suite (`cargo test --all`) and require zero failures.

## Writable paths
- `src/`
- `tests/`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --all 2>&1 | tail -5
```
Must: `cargo test --all` exits 0 with 0 failed.

## Receipt
- full test output tail in receipt
