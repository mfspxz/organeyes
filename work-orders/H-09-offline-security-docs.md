# H-09: Document offline operation and security limitations

- **Workstream:** H — Integration and release
- **Order:** H-09
- **Prerequisites:** F-15, G-10

## Objective
Write SECURITY.md: what runs offline, what needs network (Groq), credential handling rules, and the hash-chain limitations from F-15.

## Writable paths
- `docs/SECURITY.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
test -s docs/SECURITY.md && grep -qi "offline" docs/SECURITY.md
```
Must: SECURITY.md exists and separates offline vs networked operation.

## Receipt
- doc in receipt
