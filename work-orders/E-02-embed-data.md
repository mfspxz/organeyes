# E-02: Embed graph data safely

- **Workstream:** E — HTML board
- **Order:** E-02
- **Prerequisites:** E-01

## Objective
Embed the board payload inside the generated HTML via a JSON script tag using safe escaping (no `</script>` breakouts), so the artifact is one self-contained file.

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib board::embed 2>&1 | tail -3
```
Must: Embed tests pass: payload containing `</script>` survives embedding intact and parseable.

## Receipt
- `cargo test` output in receipt
