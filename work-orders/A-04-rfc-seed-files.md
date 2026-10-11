# A-04: Verify all referenced RFC and seed files exist

- **Workstream:** A — Repository and contracts
- **Order:** A-04
- **Prerequisites:** none

## Objective
Walk every file path referenced by RFC-001-organeyes.md and the seed data, confirm each exists and is non-empty, and record the inventory so later orders never chase missing inputs.

## Writable paths
- `docs/baseline/file-inventory.txt`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
python3 -c "import re,os; refs=set(re.findall(r'[\w./-]+\.(?:md|jsonl|json|rs|toml)', open('RFC-001-organeyes.md').read())); missing=[r for r in refs if not os.path.exists(r)]; open('docs/baseline/file-inventory.txt','w').write('\n'.join(sorted(refs))); print('missing:', missing); assert not missing"
```
Must: file-inventory.txt exists and the script prints `missing: []`.

## Receipt
- file-inventory.txt in receipt
