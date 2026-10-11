# G-10: Prove stub performs no network calls

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-10
- **Prerequisites:** G-08

## Objective
Run the stub under a network-blocking harness (or with a socket-call counter) and assert zero outbound connections.

## Writable paths
- `src/judge.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib judge::stub_no_network 2>&1 | tail -3
```
Must: Test passes: stub completes with zero observed network syscalls/connections.

## Receipt
- `cargo test` output in receipt
