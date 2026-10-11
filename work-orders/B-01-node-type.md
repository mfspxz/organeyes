# B-01: Implement node type

- **Workstream:** B — Typed store
- **Order:** B-01
- **Prerequisites:** A-17

## Objective
Implement the Node struct (id: NodeId, label, layer: Layer, confidence: Confidence, sources: Vec<Source>, attrs) in the store module with constructor validation per A-10/A-12/A-13/A-15.

## Writable paths
- `src/store.rs`
- `src/model.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::node 2>&1 | tail -3
```
Must: Node constructor tests pass: valid node builds, empty label rejected.

## Receipt
- `cargo test` output in receipt
