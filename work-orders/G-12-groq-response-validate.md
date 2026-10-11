# G-12: Validate response schemas

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-12
- **Prerequisites:** G-11

## Objective
Validate every Groq API response against the expected schema before use; malformed responses become typed errors, never silent defaults.

## Writable paths
- `src/judge.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib judge::response_schema 2>&1 | tail -3
```
Must: Schema tests pass: good responses parse, truncated/malformed ones error.

## Receipt
- `cargo test` output in receipt
