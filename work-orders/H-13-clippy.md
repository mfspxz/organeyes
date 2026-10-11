# H-13: Run Clippy with warnings denied

- **Workstream:** H — Integration and release
- **Order:** H-13
- **Prerequisites:** H-12

## Objective
Run `cargo clippy --all-targets -- -D warnings` and require zero warnings.

## Writable paths
- `src/`
- `tests/`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo clippy --all-targets -- -D warnings 2>&1 | tail -3
```
Must: Clippy exits 0 with warnings denied.

## Receipt
- clippy output in receipt
