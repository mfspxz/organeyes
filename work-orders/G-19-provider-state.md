# G-19: Record actual provider verification state

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-19
- **Prerequisites:** G-05, G-18

## Objective
Write the single source of truth for the Groq boundary: stub vs live, model id, last verification time, and what was actually proven — consumed by H-08 docs.

## Writable paths
- `docs/contracts/groq-verification-state.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
test -s docs/contracts/groq-verification-state.md && grep -qi "stub\|live" docs/contracts/groq-verification-state.md
```
Must: verification-state.md declares stub-or-live with evidence pointers.

## Receipt
- state doc in receipt
