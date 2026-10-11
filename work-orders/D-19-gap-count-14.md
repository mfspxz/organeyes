# D-19: Reconcile the expected 14-edge gap count

- **Workstream:** D — CLI and evidence queries
- **Order:** D-19
- **Prerequisites:** D-08, B-20

## Objective
Run gaps on the agency fixture and reconcile the output against the independently expected 14 missing edges; any deviation must be explained in the lane notes, not silently accepted.

## Writable paths
- `tests/gap_count.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test gap_count 2>&1 | tail -3
```
Must: Gap-count test passes: gaps reports exactly 14 missing edges on the agency fixture.

## Receipt
- `cargo test` output in receipt
