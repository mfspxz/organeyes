# B-19: Test deterministic serialization

- **Workstream:** B — Typed store
- **Order:** B-19
- **Prerequisites:** B-01, B-02

## Objective
Serializing the same graph twice must produce byte-identical output (sorted keys, stable node/edge order), so hashes and golden tests are reproducible.

## Writable paths
- `src/store.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::deterministic 2>&1 | tail -3
```
Must: Determinism test passes: two serializations of the known-answer fixture are byte-identical.

## Receipt
- `cargo test` output + sha256 of output in receipt
