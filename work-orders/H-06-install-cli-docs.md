# H-06: Write installation and CLI documentation

- **Workstream:** H — Integration and release
- **Order:** H-06
- **Prerequisites:** D-01

## Objective
Write INSTALL.md (toolchain, build, run) and CLI.md (every subcommand with examples) so a new operator can run the tool from scratch.

## Writable paths
- `docs/INSTALL.md`
- `docs/CLI.md`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
test -s docs/INSTALL.md && test -s docs/CLI.md && grep -c "organeyes" docs/CLI.md
```
Must: Both docs exist and CLI.md documents every subcommand.

## Receipt
- docs in receipt
