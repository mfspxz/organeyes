# A-06: Inspect canonical receipt signer arguments

- **Workstream:** A — Repository and contracts
- **Order:** A-06
- **Prerequisites:** none

## Objective
Document the canonical receipt signer's exact CLI arguments, input schema, and output format so H-16 lane receipts are signed identically.

## Writable paths
- `docs/contracts/receipt-signer.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -rn "receipt" ~/workspace/full-send/*.md 2>/dev/null | head -20 > docs/contracts/receipt-signer.md; test -s docs/contracts/receipt-signer.md
```
Must: receipt-signer.md is non-empty and names the signer command plus its arguments.

## Receipt
- receipt-signer.md in receipt
