# A-18: Create known-answer graph fixture

- **Workstream:** A — Repository and contracts
- **Order:** A-18
- **Prerequisites:** A-17

## Objective
Build a small hand-verified graph fixture (nodes, edges, layers, confidences) whose analytics answers are computed by hand, so C-10/C-20 have ground truth.

## Writable paths
- `fixtures/known-answer/nodes.jsonl`
- `fixtures/known-answer/edges.jsonl`
- `fixtures/known-answer/expected.json`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
python3 -c "import json; n=sum(1 for _ in open('fixtures/known-answer/nodes.jsonl')); e=sum(1 for _ in open('fixtures/known-answer/edges.jsonl')); x=json.load(open('fixtures/known-answer/expected.json')); print(n,e,sorted(x.keys())); assert n>0 and e>0 and 'betweenness' in x"
```
Must: Fixture has >0 nodes and edges, and expected.json contains hand-computed betweenness values.

## Receipt
- fixture sha256sums + expected.json in receipt
