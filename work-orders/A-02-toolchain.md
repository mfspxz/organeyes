# A-02: Verify Rust toolchain and Cargo version

- **Workstream:** A — Repository and contracts
- **Order:** A-02
- **Prerequisites:** none

## Objective
Confirm the pinned Rust toolchain and Cargo are installed and on PATH, and record their exact versions, so every lane builds against the same compiler.

## Writable paths
- `docs/baseline/toolchain.txt`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
rustc --version | tee docs/baseline/toolchain.txt && cargo --version | tee -a docs/baseline/toolchain.txt
```
Must: Both commands exit 0 and toolchain.txt contains `rustc` and `cargo` version lines.

## Receipt
- toolchain.txt contents in receipt
