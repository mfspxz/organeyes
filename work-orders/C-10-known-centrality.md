# C-10: Test known centrality values

- **Workstream:** C — Graph analytics
- **Order:** C-10
- **Prerequisites:** C-08, A-18

## Objective
Run betweenness over fixtures/known-answer and assert equality with the hand-computed expected.json values within 1e-9.

## Writable paths
- `src/analytics.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::known_answer 2>&1 | tail -3
```
Must: Known-answer test passes: computed betweenness matches expected.json within 1e-9 for every node.

## Receipt
- `cargo test` output in receipt
