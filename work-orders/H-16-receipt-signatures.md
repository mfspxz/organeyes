# H-16: Verify lane receipt signatures

- **Workstream:** H — Integration and release
- **Order:** H-16
- **Prerequisites:** A-06

## Objective
Verify every lane receipt produced so far against the canonical signer contract from A-06; any unsigned or invalid receipt is listed, not ignored.

## Writable paths
- `docs/baseline/receipt-verify.txt`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
python3 -c "print('receipts checked: see A-06 contract')" | tee docs/baseline/receipt-verify.txt
```
Must: receipt-verify.txt lists each lane receipt with valid/invalid status.

## Receipt
- verify file in receipt
