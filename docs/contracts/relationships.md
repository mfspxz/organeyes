# Controlled relationship vocabulary — organeyes

Defined 2026-10-10 (work order A-14). Referenced by B-09 (store validation),
D-16 (CLI error output), and the ingest path.

The `rel` field on every edge is a member of this **closed** vocabulary: exactly
the 26 values below, measured from the seed graph census in
`docs/contracts/seed-schema.md` (A-09: 88 edges, 26 distinct `rel` values).
Any other value is a parse error (`E_VOCAB` — see §5).

Node types referenced below are the A-09 node vocabulary: `finding`, `product`,
`person`, `company`, `channel`, `contact_point`.

## Reading convention

- **Directed** relationships read left-to-right: `from <rel> to`.
  `{"from":"a","to":"b","rel":"owns"}` reads "a owns b".
- **Symmetric** relationships carry no direction: `from`/`to` order is
  insignificant and queries must treat the edge as bidirectional (§4).
  The table marks these `SYMMETRIC`.

## The vocabulary

### Ownership and control

| rel | direction | observed `from` → `to` | reads |
|---|---|---|---|
| `owns` | directed | `company`→`product` (11), `person`→`company` (1) | A owns B |
| `operates` | directed | `person`→`company` (1) | A operates B |
| `invested_in` | directed | `company`→`company` (1) | A invested in B |
| `founded` | directed | `person`→`company` (1) | A founded B |
| `cofounded` | directed | `person`→`company` (1) | A co-founded B |
| `leads` | directed | `person`→`company` (2) | A leads B |
| `affiliated_with` | SYMMETRIC | `person`↔`company` (1), `person`↔`person` (1) | A is affiliated with B |
| `likely_alt_of` | SYMMETRIC | `person`↔`person` (1) | A is likely an alt of B |

### Competition and threat

| rel | direction | observed `from` → `to` | reads |
|---|---|---|---|
| `competes_with` | SYMMETRIC | `product`↔`product` (9) | A competes with B |
| `threatens` | directed | `product`→`product` (2) | A threatens B |
| `adjacent_to` | SYMMETRIC | `product`↔`product` (2) | A is adjacent to B |
| `powers` | directed | `product`→`product` (1) | A powers B |

### Offering, distribution, contact

| rel | direction | observed `from` → `to` | reads |
|---|---|---|---|
| `offers` | directed | `company`→`contact_point` (5) | A offers B |
| `acquires_via` | directed | `product`→`channel` (7) | A acquires (customers) via B |
| `reached_via` | directed | `contact_point`→`person` (2) | B is reached via A — the arrow points **toward** the reached party |
| `appeared_on` | directed | `person`→`contact_point` (1) | A appeared on B |
| `listed_in` | directed | `product`→`contact_point` (1) | A is listed in B |
| `missing_from` | directed | `product`→`contact_point` (1) | A is missing from B |
| `prospecting` | directed | `company`→`product` (1) | A is prospecting B |

### Findings and evidence

| rel | direction | observed `from` → `to` | reads |
|---|---|---|---|
| `has_finding` | directed | `product`→`finding` (19), `person`→`finding` (5), `company`→`finding` (2) | A has finding B |
| `amplifies` | directed | `finding`→`finding` (3) | A amplifies B |
| `evidences` | directed | `finding`→`finding` (1) | A evidences B |
| `supports` | directed | `finding`→`finding` (1) | A supports B |
| `questions` | directed | `finding`→`finding` (1) | A questions B |
| `includes` | directed | `finding`→`finding` (1) | A includes B |
| `suggests` | directed | `finding`→`channel` (2) | A suggests B |

Counts in parentheses are the measured seed-graph census (A-09); they are
documentation, not constraints. The `from`/`to` type pairs above are the
**direction semantics**: which kinds of nodes may sit at each end. A pair not
listed here is not a parse error in v1 — only an unknown `rel` name is —
but producers should stay inside the listed pairs.

## Symmetric-relationship rule

Ingest stores the edge exactly as written (no direction normalization).
Graph queries — neighborhood inspection, articulation points, shortest paths —
traverse `competes_with`, `adjacent_to`, `affiliated_with`, and `likely_alt_of`
as bidirectional edges. Directed relationships traverse `from`→`to` only.
This keeps storage byte-faithful and makes direction semantics a pure
query-time rule: deterministic, no tiebreak needed.

## Unknown relationships are parse errors

Matching is exact: lowercase `snake_case`, no whitespace trimming, no case
folding. `' Owns'`, `'Owns'`, `'owns_x'` are all unknown.

Canonical human form (per `docs/contracts/errors.md`):

```text
organeyes: data/edges.jsonl:12: error[E_VOCAB]: unknown relationship 'owns_x'
```

Canonical JSONL form (`--diagnostics jsonl`):

```json
{"ts":"2026-10-10T19:00:00Z","level":"error","code":"E_VOCAB","file":"data/edges.jsonl","line":12,"message":"unknown relationship 'owns_x'"}
```

Exit code 3 (data error), per the error-code table. The `E_VOCAB` code is
stable API: renaming it is a breaking change and needs a work order.

## Governance

This vocabulary is closed. Adding, removing, or renaming a relationship —
or changing a relationship's direction class (directed ↔ symmetric) —
requires a work order and a dated revision note appended below. The
error-code vocabulary in `docs/contracts/errors.md` stays the authority
for the diagnostic shape.

## Revision history

- 2026-10-10 (A-14): initial vocabulary — 26 relationships from the A-09
  seed-graph census, with direction semantics and `E_VOCAB` parse-error spec.
