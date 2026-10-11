[Active R&D Lab] — no CI runs on record; active development, expect rough edges.

# OrganEyes

Deterministic organization mapping across four first-class layers. The map asserts
only sourced facts; the operator plays the board.

> "What's an organization but a cute little boardgame."

Authoritative contracts live in [`docs/contracts/`](docs/contracts/). This README is
an index and summary — where it conflicts with a contract doc, the contract doc wins.

## The four layers

Every node belongs to exactly one layer (`docs/contracts/layers.md`):

| Layer | JSONL string | Covers |
|---|---|---|
| `HUMAN` | `"human"` | people, roles, influence, affiliations, relationships |
| `TECHNICAL` | `"technical"` | products, infrastructure, domains, authentication, data flows |
| `JURISDICTIONAL` | `"jurisdictional"` | entities, regulators, filings, IP, compliance |
| `MARKET` | `"market"` | competitors, customers, channels, partners, pricing |

Layer matching is exact and case-sensitive; unknown values are parse errors, never
coerced. The four-variant set is closed for v1.

## Node schema

`docs/contracts/ids.md` (identity), `docs/contracts/seed-schema.md` (observed field census).

- **ID**: `<kind>:<slug>`, ASCII lowercase, e.g. `person:sean-jordan`,
  `org:embed-ai-solutions-ltd`, `domain:managestrata-ca`. Immutable once assigned,
  never reused. Max 96 bytes.
- **`type`**: node-kind tag (`person`, `company`, `product`, `channel`, `finding`,
  `contact_point` in the seed census).
- **`label`**: human-readable display name.
- **`layer`**: one of the four canonical strings above — required.
- **`attrs`**: free-form attribute bag (observed: 63 distinct keys in the seed,
  all optional).

Example:

```json
{"id":"company:embed-ai-solutions","type":"company","label":"Embed AI Solutions Ltd",
 "layer":"jurisdictional","attrs":{"founded":2026,"location":"Vancouver"}}
```

## Edge schema

`docs/contracts/ids.md` (identity), `docs/contracts/relationships.md` (vocabulary),
`docs/contracts/sources.md` (attribution), `docs/contracts/confidence.md` (semantics).

- **ID**: opaque digest `edge:<64 lowercase hex>`, derived deterministically as
  `SHA-256(from_id + "\x00" + rel + "\x00" + to_id)`. Never caller-supplied.
  One edge per `(from, rel, to)` triple — a second source asserting the same triple
  appends to the edge's attribution, not a new edge.
- **`from` / `to`**: node IDs (directed; direction is significant).
- **`rel`**: member of the closed 26-value vocabulary (`owns`, `competes_with`,
  `acquires_via`, `offers`, `has_finding`, …). Anything else is rejected at ingest
  (`E_VOCAB`).
- **`sources`**: non-empty array of `{report_path, claim_ref, retrieved_at}`.
  An edge with no source asserts nothing verifiable and is **invalid**.
- **`confidence`**: exactly one value from the six-level scale below.

Example:

```json
{"from":"person:founder","to":"company:embed-ai-solutions","rel":"founded",
 "sources":[{"report_path":"osint/05-osint.md","claim_ref":"osint/05-osint.md#L42",
             "retrieved_at":"2026-10-10"}],
 "confidence":"confirmed"}
```

## Confidence semantics

`docs/contracts/confidence.md` — the full contract. Every edge carries exactly one
value from this total order:

| Rank | Value | Meaning |
|---|---|---|
| 6 | `confirmed` | Measured directly, or corroborated by ≥2 independent sources. Boardable as fact. |
| 5 | `likely` | One authoritative source, or strong convergent indirect evidence. |
| 4 | `plausible` | Consistent with known facts; alternatives not ruled out. A question, not a fact. |
| 3 | `argued` | Analyst reasoning chain on record; at least one premise below `confirmed`. |
| 2 | `speculative` | Hypothesis with thin evidence but a stated mechanism. A lead, never boarded as fact. |
| 1 | `unverified` | Ingested claim, no assessment. **Default for every new edge.** |

Key rules:

- New edges enter at `unverified`. Confidence moves **only on new evidence**;
  re-grading without new evidence is forbidden.
- `BELOW_CONFIRMED` (ranks 1–5) is exactly what the `gaps` query returns:
  everything the map cannot yet assert as fact.
- Trinary mapping: `confirmed` ↔ proven · `likely/plausible/argued/speculative` ↔
  inferred (ordered by warrant) · `unverified` ↔ unknown. There is no "disproven"
  level — disproven claims are retracted, never down-ranked.
- Model output may *propose* a level; only evidence *disposes*. A model can never
  mutate authoritative facts directly.

## Neutrality doctrine

The map takes no side. Authoritative data contains only sourced claims, provenance,
and confidence. Analytics (leverage points, articulation points, pressure paths —
workstream C) are deterministic functions of the graph, each shipped with an
algorithm/data-limit explanation. See `RFC-001-organeyes.md` §3 and
`docs/contracts/sources.md`.

## Contract index

| Doc | What it pins down |
|---|---|
| `docs/contracts/layers.md` | Four-layer enum, strict parsing |
| `docs/contracts/ids.md` | Node ID grammar; edge ID derivation |
| `docs/contracts/seed-schema.md` | Observed node/edge field census (seed) |
| `docs/contracts/relationships.md` | Closed 26-value `rel` vocabulary |
| `docs/contracts/sources.md` | Per-edge source attribution schema |
| `docs/contracts/confidence.md` | Six-level confidence scale + rules |
| `docs/contracts/errors.md` | Error codes (`E_VOCAB`, …) |
| `docs/contracts/chain-format.md` | Finding-ledger hash chain |
| `docs/contracts/receipt-signer.md` | Receipt signing CLI |
| `docs/contracts/receipt-verify.md` | Receipt verification behavior |
| `docs/contracts/baseline.md` | Repo baseline (A-01) |
| `docs/contracts/toolchain.md` | Rust toolchain contract |
| `docs/contracts/groq-integration.md` | Groq integration (100% Groq policy) |
