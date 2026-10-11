# G-14: Implement timeout and rate-limit handling

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-14
- **Prerequisites:** G-11

## Objective
Implement request timeouts and 429 backoff with a bounded retry budget; exhaustion surfaces a typed error naming the limit hit.

## Writable paths
- `src/judge.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib judge::timeouts 2>&1 | tail -3
```
Must: Timeout tests pass: a hanging endpoint trips the timeout and returns the typed error.

## Receipt
- `cargo test` output in receipt
