# G-17: Prevent model output from directly mutating authoritative facts

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-17
- **Prerequisites:** G-11, B-14

## Objective
Model output may propose findings but must never write directly to the graph store or ledger; mutations go through validated constructors only — test the barrier.

## Writable paths
- `src/judge.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --lib judge::mutation_barrier 2>&1 | tail -3
```
Must: Barrier test passes: judge has no code path calling store insert or ledger append directly.

## Receipt
- `cargo test` output in receipt
