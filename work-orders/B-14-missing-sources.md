# B-14: Reject missing required sources

- **Workstream:** B — Typed store
- **Order:** B-14
- **Prerequisites:** B-08, B-03

## Objective
A node or edge with zero sources must be rejected (or flagged per the frozen interface), since provenance is structural per A-15.

## Writable paths
- `src/store.rs`
- `tests/store_errors.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test store_errors no_sources 2>&1 | tail -3
```
Must: Missing-source test passes against fixtures/malformed/no-sources.jsonl.

## Receipt
- `cargo test` output in receipt
