# Confidence levels — OrganEyes contract (A-13)

Every edge (and, where attached, every node attribute claim) carries exactly one
confidence value from the six-level controlled vocabulary below. The scale is a
**total order**: any two values are comparable, and the store sorts/filters on it
deterministically. Values outside this vocabulary are rejected at ingest
(`E_VOCAB`, see `docs/contracts/errors.md`).

## The six levels

| rank | value | what evidence it requires | how the board treats it |
|---|---|---|---|
| 6 | `confirmed` | Measured directly, or corroborated by **two or more independent sources**. | Boardable as fact. Asserted by the map. |
| 5 | `likely` | One authoritative source, or strong convergent indirect evidence. | Actable with the hedge stated. |
| 4 | `plausible` | Consistent with known facts; alternative explanations **not** ruled out. | A question to investigate, not a fact to act on. |
| 3 | `argued` | Explicit analyst reasoning chain on record: conclusion follows from stated premises, but **at least one premise is itself below `confirmed`**. | A defended inference. Falsifiable at the premise level. |
| 2 | `speculative` | Hypothesis with thin or no direct evidence, but a stated mechanism. Tracked, not acted on. | A lead. Never boarded as fact. |
| 1 | `unverified` | Ingested claim; no assessment performed. **Default for every new edge.** | Raw intake. Invisible to analytics until assessed. |

Total order (highest to lowest):

```
confirmed > likely > plausible > argued > speculative > unverified
```

`argued` outranks `speculative`: an inference with stated, falsifiable premises
carries more epistemic warrant than a bare hypothesis. (Note:
`docs/contracts/seed-schema.md` §"Confidence scale" lists the same six values
sorted by **frequency**, not rank — rank is defined here.)

## The below-confirmed threshold

**`BELOW_CONFIRMED`** — every value with rank < 6, i.e.
`{likely, plausible, argued, speculative, unverified}`.

The `gaps` query returns exactly the edges at `BELOW_CONFIRMED` confidence:
anything the map cannot yet assert as fact. Per the seed inventory, 14 of 88
edges are `BELOW_CONFIRMED` (12 conformant + 2 non-conformant, see below).

## Assignment and promotion rules

1. Confidence is set by the ingesting lane or the operator **from the evidence**,
   never by model assertion alone. A model may *propose* a level; only evidence
   *disposes*. (Model output cannot mutate authoritative facts directly.)
2. New edges enter at `unverified`. There is no higher default.
3. Confidence moves **only on new evidence**, with `source` provenance updated at
   the same time. Re-grading without new evidence is forbidden.
4. `E_VOCAB` rejects any value outside the six at ingest — fail-closed.

## Trinary mapping

OrganEyes works trinary (proven / disproven / unknown), never binary:

- **proven** ↔ `confirmed`
- **inferred** ↔ `likely`, `plausible`, `argued`, `speculative` (ordered by warrant)
- **unknown** ↔ `unverified`

**Disproven** has no confidence level: a disproven claim is retracted from the
board (or marked retracted with provenance), never merely down-ranked. A low
confidence value means "weakly supported", never "known false".

## Known seed-data finding (not fixed here)

2 of 88 seed edges carry free text in the `confidence` field instead of a
vocabulary value (both `has_finding` edges sourced to
`competition/11-voc-intel.md`: `"asymmetric wedge StrataPress cannot copy"`,
`"paid-module capture opportunity"`). The seed is read-only for workstream A;
the store workstream (B) must quarantine-or-reject such edges at ingest per
`E_VOCAB` rather than silently boarding them.
