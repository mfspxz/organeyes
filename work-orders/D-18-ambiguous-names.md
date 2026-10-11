# D-18: Test ambiguous entity names

- **Workstream:** D — CLI and evidence queries
- **Order:** D-18
- **Prerequisites:** D-03

## Objective
Querying a label that matches multiple nodes must list the candidates and exit 3, never silently pick one.

## Writable paths
- `src/query.rs`
- `tests/cli_ambiguous.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test cli_ambiguous 2>&1 | tail -3
```
Must: Ambiguity test passes: multi-match query lists candidates and exits 3.

## Receipt
- `cargo test` output in receipt
