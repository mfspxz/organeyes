# A-05: Inspect full-send brief-lint input contract

- **Workstream:** A — Repository and contracts
- **Order:** A-05
- **Prerequisites:** none

## Objective
Read the full-send brief-lint script and document exactly what a valid lane brief must contain (fields, forbidden git ops, lint exit codes), so D-11 briefs pass first time.

## Writable paths
- `docs/contracts/brief-lint.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
ls ~/workspace/full-send/brief-lint.sh && head -50 ~/workspace/full-send/brief-lint.sh > docs/contracts/brief-lint.md && bash -n ~/workspace/full-send/brief-lint.sh
```
Must: brief-lint.md exists and `bash -n` syntax-checks the lint script clean.

## Receipt
- brief-lint.md excerpt + lint script sha256 in receipt
