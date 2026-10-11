# E-13: Verify zero external asset references

- **Workstream:** E — HTML board
- **Order:** E-13
- **Prerequisites:** E-02

## Objective
The generated board.html must reference no external URLs (no CDNs, fonts, images) — fully offline-capable.

## Writable paths
- `src/board.rs`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
cargo run --quiet -- board --out /tmp/b.html --nodes fixtures/agency/nodes.jsonl --edges fixtures/agency/edges.jsonl && grep -o 'https\?://[^"'"' ]*' /tmp/b.html | grep -v '^https://$' | wc -l
```
Must: External-URL count in board.html is 0.

## Receipt
- grep output (0) in receipt
