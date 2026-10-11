# B-06: Implement relationship parser

- **Workstream:** B — Typed store
- **Order:** B-06
- **Prerequisites:** B-02

## Objective
Implement FromStr for Relationship over the closed vocabulary from A-14, rejecting free-text labels with a diagnostic that lists the allowed set.

## Writable paths
- `src/store.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib store::relationship 2>&1 | tail -3
```
Must: Relationship parser tests pass: every vocab term round-trips; 'likes' rejected with allowed-set hint.

## Receipt
- `cargo test` output in receipt
