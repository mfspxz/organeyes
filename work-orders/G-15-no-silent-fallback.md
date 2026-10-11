# G-15: Reject silent cross-provider fallback

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-15
- **Prerequisites:** G-11

## Objective
Any fallback from Groq to the stub (or anywhere else) must be explicit and logged; add a test that fails if a silent fallback path exists.

## Writable paths
- `src/judge.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib judge::no_silent_fallback 2>&1 | tail -3
```
Must: Test passes: provider switches always emit a logged, explicit event.

## Receipt
- `cargo test` output in receipt
