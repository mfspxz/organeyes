# G-13: Bound request and response sizes

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-13
- **Prerequisites:** G-11

## Objective
Enforce max request/response byte budgets in the adapter; oversized payloads are rejected before sending, not truncated mid-stream.

## Writable paths
- `src/judge.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib judge::size_bounds 2>&1 | tail -3
```
Must: Size tests pass: over-budget request is rejected pre-send.

## Receipt
- `cargo test` output in receipt
