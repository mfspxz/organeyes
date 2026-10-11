# A-12: Define four-layer enum and serialization

- **Workstream:** A — Repository and contracts
- **Order:** A-12
- **Prerequisites:** A-10

## Objective
Define the Layer enum (HUMAN, TECHNICAL, JURISDICTIONAL, MARKET) with serde serialization to exact uppercase strings and a total ordering, per the RFC.

## Writable paths
- `src/model.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -n "enum Layer" src/model.rs && cargo check 2>&1 | tail -1
```
Must: `cargo check` passes and Layer serializes to exactly HUMAN/TECHNICAL/JURISDICTIONAL/MARKET.

## Receipt
- `cargo check` output + serde test snippet in receipt
