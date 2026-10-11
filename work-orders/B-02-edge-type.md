# B-02: Implement edge type

- **Workstream:** B — Typed store
- **Order:** B-02
- **Prerequisites:** B-01

## Objective
Implement the Edge struct (id: EdgeId, from: NodeId, to: NodeId, rel: Relationship, confidence, sources) with constructor validation per A-11/A-14.

## Writable paths
- `src/store.rs`
- `src/model.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::edge 2>&1 | tail -3
```
Must: Edge constructor tests pass: valid edge builds, unknown relationship string rejected.

## Receipt
- `cargo test` output in receipt
