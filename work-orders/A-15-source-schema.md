# A-15: Define source attribution schema

- **Workstream:** A — Repository and contracts
- **Order:** A-15
- **Prerequisites:** A-10

## Objective
Define the Source record (uri/title/accessed/provenance-note) that every node and edge must carry, so provenance is structural, not decorative.

## Writable paths
- `src/model.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
grep -n "pub struct Source" src/model.rs && cargo check 2>&1 | tail -1
```
Must: `cargo check` passes and Source has uri, title, and accessed fields.

## Receipt
- `cargo check` output in receipt
