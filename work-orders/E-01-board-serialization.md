# E-01: Define graph-to-board serialization

- **Workstream:** E — HTML board
- **Order:** E-01
- **Prerequisites:** D-10

## Objective
Define the exact JSON payload the board HTML consumes (nodes with id/label/layer/confidence/xy, edges with from/to/rel), versioned, so the renderer never depends on internal Rust structs.

## Writable paths
- `src/board.rs`
- `docs/schema/board-payload.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib board::payload 2>&1 | tail -3
```
Must: Payload tests pass: serialization matches docs/schema/board-payload.md field-for-field.

## Receipt
- `cargo test` output + payload doc in receipt
