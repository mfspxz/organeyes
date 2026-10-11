# B-04: Implement confidence type

- **Workstream:** B — Typed store
- **Order:** B-04
- **Prerequisites:** B-01

## Objective
Implement Confidence parsing from string/int with the six-level ordering from A-13, including a strict mode that rejects out-of-range values.

## Writable paths
- `src/store.rs`
- `src/model.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::confidence 2>&1 | tail -3
```
Must: Confidence tests pass: all six levels parse and order correctly; level 7 rejected.

## Receipt
- `cargo test` output in receipt
