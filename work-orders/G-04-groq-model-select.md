# G-04: Select the strongest suitable available Groq model for coding and reasoning

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-04
- **Prerequisites:** G-03

## Objective
From the live catalog (or the documented fallback), pick the strongest model suitable for codegen and reasoning and record the selection rationale.

## Writable paths
- `docs/contracts/groq-model-selection.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
test -s docs/contracts/groq-model-selection.md && grep -qi "rationale" docs/contracts/groq-model-selection.md
```
Must: model-selection.md names one model ID and gives the rationale.

## Receipt
- selection doc in receipt
