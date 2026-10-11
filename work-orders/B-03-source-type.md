# B-03: Implement source reference type

- **Workstream:** B — Typed store
- **Order:** B-03
- **Prerequisites:** B-01

## Objective
Implement Source parsing/normalization (uri required, title defaulting, accessed timestamp) so every provenance record is well-formed before it attaches to a node or edge.

## Writable paths
- `src/store.rs`
- `src/model.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::source 2>&1 | tail -3
```
Must: Source tests pass: missing uri rejected, accessed defaults to now.

## Receipt
- `cargo test` output in receipt
