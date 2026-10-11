# A-10: Define stable node identifier type

- **Workstream:** A — Repository and contracts
- **Order:** A-10
- **Prerequisites:** none

## Objective
Define the canonical NodeId type (string newtype, allowed charset, max length, normalization rules) in the shared types module so every workstream constructs node IDs identically.

## Writable paths
- `src/model.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -n "pub struct NodeId" src/model.rs && cargo check 2>&1 | tail -2
```
Must: `cargo check` passes and NodeId is a validated newtype (not a bare String) in model.rs.

## Receipt
- `cargo check` output + NodeId definition snippet in receipt
