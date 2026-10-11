# A-08: Read existing finding-chain format from ledger

- **Workstream:** A — Repository and contracts
- **Order:** A-08
- **Prerequisites:** none

## Objective
Read the current ledger's finding-chain record format (fields, hash linkage, canonical serialization if any) and document it as the input contract for workstream F.

## Writable paths
- `docs/contracts/finding-chain.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
ls ~/ledger/ledger.py && grep -n "prev\|hash\|chain" ~/ledger/ledger.py | head -30 > docs/contracts/finding-chain.md; test -s docs/contracts/finding-chain.md
```
Must: finding-chain.md is non-empty and shows the prev-hash linkage fields.

## Receipt
- finding-chain.md in receipt
