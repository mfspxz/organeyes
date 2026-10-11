# Contract: receipt signer (`~/workspace/bin/sign-receipt.sh`)

Work order A-06 — inspected 2026-10-10. Source of truth: the script itself plus
`~/workspace/proof-ledger/rs/src/envelope.rs`.

## CLI arguments

```
sign-receipt.sh <payload.json> <lane> <wave> [out.done.json]
```

| Position | Name | Required | Semantics |
|---|---|---|---|
| 1 | `payload.json` | yes | Path to the inner receipt JSON object. Must contain `lane`, `wave`, `status`. |
| 2 | `lane` | yes | Lane identifier. MUST equal `payload.lane` (anti-replay binding). |
| 3 | `wave` | yes | Wave identifier. MUST equal `payload.wave` (anti-replay binding). |
| 4 | `out.done.json` | no | Destination path for the sealed envelope. Defaults to stdout (`/dev/stdout`). |

Environment override: `PL_BIN` (default `$HOME/workspace/proof-ledger/rs/target/debug/pl`)
points at the `pl` binary that performs the envelope wrap.

## Pre-sign normalization (done inside the script)

1. The payload is parsed as JSON; a non-object payload is rejected.
2. `payload.lane != <lane>` → reject (exit non-zero).
3. `payload.wave != <wave>` → reject (exit non-zero).
4. `payload.status` must be exactly `done`, `failed`, or `blocked` → otherwise reject.
5. If `ts` is absent, it is injected as RFC3339 UTC (`YYYY-MM-DDTHH:MM:SSZ`).

## Envelope wrap call

After normalization the script invokes:

```
pl envelope op=wrap \
  "actor=lucidota/<lane>" \
  "claim_id=fullsend:<wave>/<lane>" \
  status=claimed \
  "payload=<normalized payload JSON>"
```

## Envelope output format (`lucidota-receipt/1`)

All fields required; canonical JSON sorts keys. Verifiers reject any other `env`.

| Field | Value |
|---|---|
| `env` | `"lucidota-receipt/1"` (envelope version) |
| `ts` | RFC3339 UTC timestamp of sealing |
| `actor` | who sealed it — here always `lucidota/<lane>` |
| `claim_id` | the claim the receipt speaks about — here `fullsend:<wave>/<lane>` |
| `status` | `claimed` \| `established` \| `authorized` (receipt standing) |
| `payload` | arbitrary JSON object (the lane receipt record) |
| `payload_hash` | sha256 over canonical JSON of `payload` |
| `prev_hash` | sha256 seal of the previous envelope, or `"GENESIS"` |
| `sig` | `"HS256:<hex>"` — HMAC-SHA256 over the canonical envelope minus `seal` and minus `sig`, keyed by the authority key. REQUIRED; verifiers reject missing/malformed/invalid sigs. |
| `seal` | sha256 over canonical JSON of the envelope minus `seal` (covers `sig`, binding the signature into the chain). |

Authenticity model: the `seal` is plain sha256 (anyone can mint a well-formed
envelope); the `sig` is keyed — only the authority-key holder produces a valid one.
Algorithm choice is documented in `envelope.rs`: HS256 (RFC 2104 HMAC over the
audited `sha2` crate — not hand-rolled crypto), because sign and verify both live
inside the authority's custody boundary on this machine. The `sig` field is
algorithm-agile (`ALG:hex`); verifiers dispatch on the prefix and reject unknown
algorithms.

## Key custody (fail-closed)

- The authority key is read from `$PL_SIG_KEY` or `~/workspace/keys/PL_SIG_KEY`
  (mode 600). It is NEVER logged, NEVER embedded in errors, NEVER committed.
- Fail-closed conditions (script exits non-zero, no receipt written):
  - `pl` binary not executable at `$PL_BIN`
  - payload file missing or not a JSON object
  - lane/wave argument mismatch against the payload (anti-replay)
  - `status` not in `done|failed|blocked`
  - authority key unavailable

## Dry-run / no-key behavior

The script cannot produce a sealed envelope without the authority key — it exits
non-zero instead of writing an unsigned receipt. An unsigned `.done.json` is
forgeable and is REJECTED by the wave-done hook; it is never boardable. There is
no `--dry-run` flag: to exercise the argument validation without a key, invoke the
script and observe the fail-closed exit (non-zero) rather than an output file.

## Usage for this workstream

```
~/workspace/bin/sign-receipt.sh <payload.json> organeyes-a-06 organeyes-w1a \
  ~/workspace/full-send/waves/organeyes-w1a/organeyes-a-06-receipt-signer-args.done.json
```

where `<payload.json>` holds
`{lane: "organeyes-a-06", wave: "organeyes-w1a", status, summary, evidence_paths[],
gates_moved[], next_gaps[]}`.
