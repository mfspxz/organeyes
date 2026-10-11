# C-02: Define directed graph traversal semantics

- **Workstream:** C — Graph analytics
- **Order:** C-02
- **Prerequisites:** C-01

## Objective
Document and pin the traversal contract: directed edges only, self-edges visited once, multi-edges collapsed or counted per B-15/B-16, visited-set semantics.

## Writable paths
- `src/analytics.rs`
- `docs/contracts/traversal.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib analytics::traversal_contract 2>&1 | tail -3
```
Must: Contract tests pass and docs/contracts/traversal.md states the semantics in one page.

## Receipt
- `cargo test` output + traversal.md in receipt
