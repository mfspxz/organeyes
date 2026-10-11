# B-16: Define duplicate relationship behavior

- **Workstream:** B — Typed store
- **Order:** B-16
- **Prerequisites:** B-02

## Objective
Specify and implement what happens when two edges share the same (from, to, relationship) triple (merge, keep-both, or reject), with a test pinning the behavior.

## Writable paths
- `src/store.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::dup_relationship 2>&1 | tail -3
```
Must: Duplicate-relationship test passes and documents the chosen behavior in a doc comment.

## Receipt
- `cargo test` output in receipt
