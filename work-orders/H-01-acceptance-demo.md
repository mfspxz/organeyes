# H-01: Implement sourced acceptance demo

- **Workstream:** H — Integration and release
- **Order:** H-01
- **Prerequisites:** D-20

## Objective
Build a scripted demo (`demo.sh`) that ingests the agency graph and runs query/leverage/path/gaps/board, printing every result with its source citations — the reproducible acceptance walkthrough.

## Writable paths
- `demo.sh`
- `docs/acceptance-demo.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
bash demo.sh > /tmp/demo.out 2>&1; echo "exit=$?"; grep -c "source" /tmp/demo.out
```
Must: demo.sh exits 0 and its output cites sources for every claim.

## Receipt
- demo output in receipt
