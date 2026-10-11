# B-20: Load the agency graph into an isolated fixture copy

- **Workstream:** B — Typed store
- **Order:** B-20
- **Prerequisites:** B-07, B-08, A-18

## Objective
Copy the real agency graph seed into fixtures/agency/ (never mutating the original) and load it through the full ingest pipeline as the integration target for C, D, and E.

## Writable paths
- `fixtures/agency/nodes.jsonl`
- `fixtures/agency/edges.jsonl`
- `tests/agency_load.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo test --test agency_load 2>&1 | tail -5
```
Must: agency_load test passes: full ingest of the agency fixture yields >0 nodes, zero rejected records.

## Receipt
- counts + `cargo test` output in receipt
