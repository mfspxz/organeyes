# D-12: Implement log command interface

- **Workstream:** D — CLI and evidence queries
- **Order:** D-12
- **Prerequisites:** F-06

## Objective
Implement `organeyes log` appending a finding record to the finding ledger via the F-06 append operation.

## Writable paths
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- log --text "smoke" --source "test" 2>&1 | tail -2
```
Must: Log exits 0 and the ledger gains exactly one record.

## Receipt
- command output + ledger tail in receipt
