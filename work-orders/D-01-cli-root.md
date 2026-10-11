# D-01: Implement CLI root and help

- **Workstream:** D — CLI and evidence queries
- **Order:** D-01
- **Prerequisites:** A-17

## Objective
Implement the `organeyes` binary root with clap-style subcommand dispatch and `--help` output listing every subcommand with one-line descriptions.

## Writable paths
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- --help 2>&1 | grep -cE "ingest|query|leverage|board"
```
Must: `--help` exits 0 and names at least ingest, query, leverage, and board.

## Receipt
- help text in receipt
