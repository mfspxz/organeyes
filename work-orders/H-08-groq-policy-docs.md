# H-08: Document Groq-only inference policy

- **Workstream:** H — Integration and release
- **Order:** H-08
- **Prerequisites:** G-19

## Objective
Write AI-POLICY.md from the G-19 verification state: which model, when the stub is used, the no-fallback rule, and the trust boundary.

## Writable paths
- `docs/AI-POLICY.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
test -s docs/AI-POLICY.md && grep -qi "groq" docs/AI-POLICY.md
```
Must: AI-POLICY.md exists and states the Groq-only rule with the verified model.

## Receipt
- doc in receipt
