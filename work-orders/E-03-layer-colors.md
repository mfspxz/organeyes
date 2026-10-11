# E-03: Implement layer color mapping

- **Workstream:** E — HTML board
- **Order:** E-03
- **Prerequisites:** E-01, A-12

## Objective
Freeze the four layer→color assignments in one constant map used by both the renderer and the legend, with distinct, colorblind-safe hues.

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib board::colors 2>&1 | tail -3
```
Must: Color tests pass: four layers map to four distinct hex colors.

## Receipt
- `cargo test` output in receipt
