# G-16: Treat graph text as untrusted model input

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-16
- **Prerequisites:** G-11

## Objective
All graph text sent to the model is treated as untrusted: the adapter must not let node/edge labels alter instructions (document the boundary; test with a prompt-injection label).

## Writable paths
- `src/judge.rs`
- `docs/contracts/model-trust-boundary.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib judge::injection 2>&1 | tail -3
```
Must: Injection test passes: a label containing 'ignore previous instructions' does not change adapter behavior.

## Receipt
- `cargo test` output + trust doc in receipt
