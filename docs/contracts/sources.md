# Source attribution schema — per-edge (work order A-15)

## Purpose

The neutrality doctrine (RFC-001 §3) says the map asserts only sourced facts.
This schema is the mechanism: an edge asserts a relationship, and its `sources`
field is the evidence it stands on. An edge with no source asserts nothing
verifiable — it is **invalid** and must be rejected at ingest.

Source attribution is orthogonal to the six-level confidence scale
(`docs/contracts/seed-schema.md`): confidence is the analyst's belief level;
`sources` is the evidence pointer. A `confirmed` edge with no source is still invalid.

## Canonical form (v1)

Every edge carries `sources`: a non-empty array of source objects.

| field | type | required | description |
|---|---|---|---|
| `report_path` | string | yes | Path to the report containing the claim, relative to the report root. e.g. `osint/05-osint.md`, `MEMORY.md`, `ledger/ledger-0001.jsonl` |
| `claim_ref` | string | yes | Atomic claim pointer inside the report. e.g. `MASTER-FINDINGS.jsonl#F-014`, `00-ADVERSARIAL-RUNDOWN.md §3`, `MEMORY.md#L42`, `ledger seq=255` |
| `retrieved_at` | string | yes | ISO-8601 calendar date `YYYY-MM-DD` on which the underlying observation was made or retrieved |
| `via` | string | no | Custody chain when the report re-states another source. e.g. `spider→09-spider.md` |
| `quote` | string | no | Short verbatim excerpt from the report supporting the edge |

## Validation rules (deterministic — for the B-workstream typed store)

1. `sources` must be present, an array, length ≥ 1. Missing, null, or empty → edge
   **INVALID**; the ingest rejects the edge (fail-closed, never silently dropped —
   report it as a validation error per `docs/contracts/errors.md`).
2. Every entry must have `report_path`, `claim_ref`, `retrieved_at` present and
   non-empty strings. Any missing/empty required field → entry invalid → edge invalid.
3. `retrieved_at` must match `^\d{4}-\d{2}-\d{2}$`, be a real calendar date, and not
   be after the ingest date.
4. `report_path` must have no empty segments and no `..` (no escape above the report root).
5. Multiple entries denote corroboration; each entry is validated independently.
6. Unknown optional fields are ignored. Any deviation from the required shape → invalid.

## Legacy normalization (seed fixture boundary only)

The agency-graph seed (88 edges, measured in `docs/contracts/seed-schema.md`) uses a
flat string `attrs.source`. The fixture loader (B-20) normalizes it at the boundary:

- `"osint/05-osint.md"` → one entry with that `report_path`
- `"osint/05-osint.md+osint/09-spider.md"` → two entries (split on `+`)
- `"MEMORY.md"` → one entry with `report_path: "MEMORY.md"`

Normalized seed edges carry `"legacy": true`. For legacy edges only, `claim_ref` and
`retrieved_at` may carry the sentinel `"seed:unresolved"` — accepted **only** with the
`legacy: true` marker. New edges must never use sentinels; inventing a claim reference
or date is fabrication. This keeps "no source = invalid" absolute while honestly
recording what the seed does and does not pin down.

## Worked example

```json
{
  "from": "person:founder",
  "to": "company:embed-ai",
  "rel": "owns",
  "sources": [
    {
      "report_path": "osint/05-osint.md",
      "claim_ref": "MASTER-FINDINGS.jsonl#F-003",
      "retrieved_at": "2026-10-09"
    }
  ]
}
```

## Related contracts

- RFC-001 §3 — per-edge source attribution requirement, neutrality doctrine
- `docs/contracts/seed-schema.md` — measured legacy `attrs.source` form (88/88 edges)
- `docs/contracts/chain-format.md` — provenance hash-chain for the finding log
- `docs/contracts/errors.md` — validation-error reporting on ingest rejection
