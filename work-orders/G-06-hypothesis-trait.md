# G-06: Define hypothesis-scoring trait

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-06
- **Prerequisites:** G-04

## Objective
Define the HypothesisScorer trait (score(hypothesis, evidence) -> f64 with documented range) in the judge module per the frozen interfaces.

## Writable paths
- `src/judge.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -n "trait HypothesisScorer" src/judge.rs && cargo check 2>&1 | tail -1
```
Must: `cargo check` passes and the trait exists with the documented signature.

## Receipt
- `cargo check` output in receipt
