# Receipt verification contract — `~/workspace/bin/verify-receipt.sh`

Source of truth: `~/workspace/bin/verify-receipt.sh` (read 2026-10-10).
The wave-done hook and the driver run this before boarding any lane verdict.
This is what closes RT-SWEEP-2026-10-08-002: forging a verdict requires the
authority key, not just workspace write access.

## Invocation

```
verify-receipt.sh <receipt.done.json>
```

- Exit `0` = ACCEPT — payload JSON is printed to stdout for the driver.
- Exit `1` = REJECT — reason on stderr.
- Exit `2` = usage/tooling error (wrong args, `pl` binary not executable,
  receipt file not found).

## Checks (ALL must pass)

### 1. Envelope signature verification (fail-closed)

Runs `pl envelope op=verify file=<receipt>` (the `lucidota-receipt/1` envelope
verifier, via `$PL_BIN`, default
`~/workspace/proof-ledger/rs/target/debug/pl`). A missing or bad authority
signature is a REJECT — including when the key itself is unavailable. No
unsigned receipt is ever boardable.

### 2. Anti-replay binding

Derived entirely from the receipt's location on disk — no trust in the payload:

- `payload.wave` MUST equal the receipt's parent directory name
  (e.g. a receipt at `waves/organeyes-w1/<lane>.done.json` must carry
  `"wave": "organeyes-w1"`).
- `payload.lane` MUST equal the filename minus the `.done.json` suffix
  (e.g. `organeyes-a-07-wave-done-verify.done.json` must carry
  `"lane": "organeyes-a-07-wave-done-verify"`).
- A filename that does not match `<lane>.done.json` is a REJECT.

This binds each signed payload to exactly one wave directory and one lane
slot: a valid signature cannot be replayed into a different wave or lane.

### 3. Payload sanity

- `payload.status` MUST be one of `done | failed | blocked`.
- `payload.ts` MUST be present (freshness element).
- `envelope.ts` MUST be present.

## Accepted payload shape

Matches the receipt convention in the generated work-order briefs
(workstreams A–H):

```json
{
  "lane": "<lane id, == filename>",
  "wave": "<wave id, == parent dir>",
  "status": "done|failed|blocked",
  "summary": "...",
  "evidence_paths": [],
  "gates_moved": [],
  "next_gaps": []
}
```

## Verification behavior notes

- The payload is parsed with python3; no key material is touched during checks
  2 and 3.
- `set -euo pipefail` — any unexpected failure aborts to a non-ACCEPT state.
- On ACCEPT, stdout carries ONLY the payload JSON (the driver consumes it);
  diagnostics go to stderr.
