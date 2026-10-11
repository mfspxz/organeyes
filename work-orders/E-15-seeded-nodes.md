# E-15: Verify all expected seeded nodes appear

- **Workstream:** E — HTML board
- **Order:** E-15
- **Prerequisites:** E-04, B-20

## Objective
Render the board for the agency fixture and assert every seeded node id appears in the payload exactly once.

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib board::seeded 2>&1 | tail -3
```
Must: Seeded-node test passes: payload node ids equal the fixture's node id set.

## Receipt
- `cargo test` output in receipt
