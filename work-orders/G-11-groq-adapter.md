# G-11: Implement Groq-only provider adapter

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-11
- **Prerequisites:** G-04, G-08

## Objective
Implement the Groq adapter behind the traits: it calls only api.groq.com endpoints, with the selected model, and contains no code path referencing any other provider.

## Writable paths
- `src/judge.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -ri "openai\|anthropic\|gemini\|deepseek" src/judge.rs | grep -v "//" | wc -l
```
Must: Zero non-Groq provider references exist in judge.rs, and `cargo check` passes.

## Receipt
- `cargo check` output + grep count 0 in receipt
