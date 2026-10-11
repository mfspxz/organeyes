# F-01: Read and specify canonical ledger format

- **Workstream:** F — Finding ledger
- **Order:** F-01
- **Prerequisites:** A-08

## Objective
Turn the A-08 findings into a frozen spec doc: exact record fields, order, and hash-linkage rules for the finding ledger.

## Writable paths
- `docs/schema/finding-ledger.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
test -s docs/schema/finding-ledger.md && grep -qi "prev_hash\|prev" docs/schema/finding-ledger.md
```
Must: finding-ledger.md exists and specifies the prev-hash linkage field.

## Receipt
- spec doc in receipt
