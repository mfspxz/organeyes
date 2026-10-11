# G-01: Inspect installed Groq integration

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-01
- **Prerequisites:** none

## Objective
Locate the existing Groq integration in the workspace (skill dir, client code, env wiring) and document where it lives and how it is invoked, without printing any secret values.

## Writable paths
- `docs/contracts/groq-integration.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
ls ~/workspace/skills/groq 2>/dev/null; grep -rli "groq" ~/workspace/skills/groq 2>/dev/null | head -5 | tee docs/contracts/groq-integration.md
```
Must: groq-integration.md names the integration location and invocation path with zero secret values.

## Receipt
- integration doc in receipt
