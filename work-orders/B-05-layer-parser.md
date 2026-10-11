# B-05: Implement layer parser

- **Workstream:** B — Typed store
- **Order:** B-05
- **Prerequisites:** B-04

## Objective
Implement FromStr for Layer accepting exact uppercase names (and documented aliases if the RFC allows), rejecting anything else with a diagnostic per A-16.

## Writable paths
- `src/store.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::layer 2>&1 | tail -3
```
Must: Layer parser tests pass: HUMAN/TECHNICAL/JURISDICTIONAL/MARKET parse; 'human' and 'FOO' rejected.

## Receipt
- `cargo test` output in receipt
