# B-12: Reject missing endpoint references

- **Workstream:** B — Typed store
- **Order:** B-12
- **Prerequisites:** B-08

## Objective
An edge whose from/to node ID was never ingested must be rejected (or quarantined per the frozen interface) with a diagnostic naming the missing endpoint.

## Writable paths
- `src/store.rs`
- `tests/store_errors.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test store_errors dangling 2>&1 | tail -3
```
Must: Dangling-endpoint test passes against fixtures/malformed/dangling-endpoint.jsonl.

## Receipt
- `cargo test` output in receipt
