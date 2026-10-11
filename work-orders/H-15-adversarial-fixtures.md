# H-15: Run adversarial fixture suite

- **Workstream:** H — Integration and release
- **Order:** H-15
- **Prerequisites:** A-19, H-11

## Objective
Run the full test suite against every fixtures/malformed file and require graceful diagnostics (no panics) on all of them.

## Writable paths
- `fixtures/malformed/`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --all -- --skip network 2>&1 | grep -ci "panicked"; echo "panics above (want 0)"
```
Must: Zero panics across the suite on malformed inputs.

## Receipt
- panic count 0 in receipt
