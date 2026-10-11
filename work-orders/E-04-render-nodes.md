# E-04: Render graph nodes

- **Workstream:** E — HTML board
- **Order:** E-04
- **Prerequisites:** E-02

## Objective
Render every node as a positioned, labeled circle/box on an SVG/canvas layer, with positions from a deterministic layout (seeded, stable across runs).

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib board::nodes 2>&1 | tail -3
```
Must: Node-render tests pass: agency graph yields one SVG node element per graph node.

## Receipt
- `cargo test` output in receipt
