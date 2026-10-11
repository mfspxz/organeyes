# A-14: Define controlled relationship vocabulary

- **Workstream:** A — Repository and contracts
- **Order:** A-14
- **Prerequisites:** A-10

## Objective
Freeze the closed set of relationship labels (e.g. employs, funds, owns, operates, regulates) as an enum with string parsing, so the graph never accumulates free-text edge labels.

## Writable paths
- `src/model.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -n "enum Relationship" src/model.rs && cargo check 2>&1 | tail -1
```
Must: `cargo check` passes and Relationship parses the full controlled vocabulary round-trip.

## Receipt
- `cargo check` output + vocabulary list in receipt
