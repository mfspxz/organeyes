# C-09: Define centrality normalization

- **Workstream:** C — Graph analytics
- **Order:** C-09
- **Prerequisites:** C-08

## Objective
Document and implement the normalization (divide by (n-1)(n-2) for directed graphs) so scores are comparable across graphs of different sizes.

## Writable paths
- `src/analytics.rs`
- `docs/contracts/centrality.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::normalization 2>&1 | tail -3
```
Must: Normalization test passes: a 4-node line graph yields the documented normalized values.

## Receipt
- `cargo test` output + centrality.md in receipt
