# C-05: Test unreachable destinations

- **Workstream:** C — Graph analytics
- **Order:** C-05
- **Prerequisites:** C-04

## Objective
Unreachable queries must return None/empty — never panic, loop, or hang — including reverse-direction-only connections.

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::unreachable 2>&1 | tail -3
```
Must: Unreachable tests pass on a fixture with a disconnected pair and a reverse-only edge.

## Receipt
- `cargo test` output in receipt
