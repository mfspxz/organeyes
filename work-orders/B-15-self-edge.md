# B-15: Define self-edge behavior

- **Workstream:** B — Typed store
- **Order:** B-15
- **Prerequisites:** B-02

## Objective
Specify and implement what happens when from == to on an edge (allowed with a flag, or rejected), with a test pinning the behavior.

## Writable paths
- `src/store.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::self_edge 2>&1 | tail -3
```
Must: Self-edge test passes and documents the chosen behavior in a doc comment.

## Receipt
- `cargo test` output in receipt
