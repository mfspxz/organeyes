# G-08: Implement deterministic AI stub

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-08
- **Prerequisites:** G-06, G-07

## Objective
Implement a deterministic stub implementing both traits with fixed, documented outputs (no network, no randomness), used whenever Groq is unavailable.

## Writable paths
- `src/judge.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib judge::stub 2>&1 | tail -3
```
Must: Stub tests pass: identical inputs yield identical outputs twice in a row.

## Receipt
- `cargo test` output in receipt
