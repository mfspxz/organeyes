# D-07: Implement path command

- **Workstream:** D — CLI and evidence queries
- **Order:** D-07
- **Prerequisites:** C-04

## Objective
Implement `organeyes path <from> <to>` printing the shortest directed path as a node sequence, or an explicit 'no path' message.

## Writable paths
- `src/main.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
A=$(python3 -c "import json; print(json.load(open('fixtures/known-answer/expected.json'))['shortest_path'][0])"); B=$(python3 -c "import json; print(json.load(open('fixtures/known-answer/expected.json'))['shortest_path'][-1])"); cargo run --quiet -- path --from "$A" --to "$B" --nodes fixtures/known-answer/nodes.jsonl --edges fixtures/known-answer/edges.jsonl 2>&1 | tail -2
```
Must: Path exits 0 and prints the hand-verified node sequence for the known pair.

## Receipt
- command output in receipt
