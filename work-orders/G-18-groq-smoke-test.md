# G-18: Run real Groq smoke test if credentials and quota permit

- **Workstream:** G — Groq-exclusive model boundary
- **Order:** G-18
- **Prerequisites:** G-02

## Objective
If G-02 found credentials, run one minimal live Groq call (short prompt, tiny budget) and record latency/tokens; if not permitted, record the skip reason — never fake it.

## Writable paths
- `docs/baseline/groq-smoke.txt`

> Lane rules: touch NOTHING outside these paths. Forbidden: `git reset` (any mode), `git stash`, `git clean -f`, `checkout --force`, `push --force`, history rewriting. Commit fixes same-turn; falsification entries ship with their fix.

## Acceptance
Run:
```
python3 ~/workspace/skills/groq/smoke.py 2>&1 | head -10 | tee docs/baseline/groq-smoke.txt || echo "skipped: no credentials/quota" | tee docs/baseline/groq-smoke.txt
```
Must: groq-smoke.txt holds real call metrics or the documented skip reason.

## Receipt
- smoke file in receipt
