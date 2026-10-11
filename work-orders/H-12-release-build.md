# H-12: Run release build

- **Workstream:** H — Integration and release
- **Order:** H-12
- **Prerequisites:** H-11

## Objective
Build with `cargo build --release` and require success with no errors.

## Writable paths
- `target/release/organeyes`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo build --release 2>&1 | tail -2 && test -x target/release/organeyes
```
Must: Release binary exists and is executable.

## Receipt
- build output in receipt
