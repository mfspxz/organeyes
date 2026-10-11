# D-13: Implement log verification command

- **Workstream:** D — CLI and evidence queries
- **Order:** D-13
- **Prerequisites:** F-07

## Objective
Implement `organeyes log verify` running the F-07 full-chain verification and reporting OK or the first broken link.

## Writable paths
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- log verify 2>&1 | tail -2
```
Must: Verify exits 0 and prints OK on an unmodified chain.

## Receipt
- command output in receipt
