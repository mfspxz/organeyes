# Seed schema — agency graph JSONL (work order A-09)

Source (read-only): `/home/hatch/workspace/growth-agency/graph/`
Measured 2026-10-10: `nodes.jsonl` = 72 lines, `edges.jsonl` = 88 lines.
Format: UTF-8 JSONL, one JSON object per line, no blank lines.

## nodes.jsonl

Top-level fields (presence across all 72 lines):

| field | type | optionality | notes |
|---|---|---|---|
| `id` | string | required (72/72) | `"prefix:slug"`; prefix always equals `type` (verified: all 72) |
| `type` | string | required (72/72) | enum — vocabulary below |
| `label` | string | required (72/72) | human-readable display name |
| `attrs` | object | required (72/72) | free-form attribute bag; always present, keys vary |

Node `type` vocabulary (counts):

| type | count |
|---|---|
| `finding` | 26 |
| `product` | 18 |
| `person` | 8 |
| `company` | 8 |
| `channel` | 7 |
| `contact_point` | 5 |

### Node `attrs` keys

All keys optional. Presence counts are out of 72 nodes; value types are the
observed JSON types (a key observed with exactly one type unless noted).

Frequent keys (≥5/72):

| key | type | present | notes |
|---|---|---|---|
| `note` | string | 35/72 | free-text annotation |
| `url` | string | 15/72 | |
| `pricing` | string | 11/72 | pricing text, e.g. tier descriptions |
| `launched` | string | 9/72 | date-ish strings |
| `what` | string | 9/72 | |
| `severity` | string | 8/72 | finding severity |
| `rank` | int | 7/72 | |
| `role` | string | 6/72 | person's role |
| `detail` | string | 6/72 | |
| `status` | string | 5/72 | e.g. `UNCONFIRMED` |

Less frequent keys (2–4/72), all `string` unless noted:

| key | type | present |
|---|---|---|
| `background` | string | 4/72 |
| `location` | string | 3/72 |
| `confidence` | string | 3/72 |
| `phone` | string | 3/72 |
| `kind` | string | 3/72 |
| `attribution` | string | 2/72 |
| `email` | string | 2/72 |
| `ai` | string | 2/72 |
| `vendor` | string | 2/72 |
| `founded` | int | 2/72 |
| `since` | string | 2/72 |
| `implication` | string | 2/72 |

Singleton keys (1/72 each) — documented for completeness:

| key | type |
|---|---|
| `reddit` | string |
| `legal_name` | null (observed once, value `null`) |
| `prior` | array of string |
| `partner_seeking_since` | string |
| `negotiating_posture` | string |
| `risk` | string |
| `notes` | string |
| `stack` | string |
| `buyers` | array of string |
| `asset` | string |
| `auth` | string |
| `claims` | string |
| `domain` | string |
| `scale` | string |
| `thesis` | string |
| `bookkeeping` | string |
| `moving` | string |
| `tenure` | string |
| `rating` | string |
| `praised_for` | string |
| `reality` | string |
| `external_clients` | string |
| `corporate_verification` | string |
| `founders` | array of string |
| `ceo` | string |
| `exec_director` | string |
| `offices` | array of string |
| `events` | string |
| `has` | string |
| `audience` | string |
| `prospect_1` | string |
| `home` | string |
| `posts` | int |
| `verdict` | string |
| `composition` | string |
| `marks` | string |
| `measured` | string |
| `source` | string |
| `path` | string |
| `via` | string |
| `freq` | string |

Total distinct node-attrs keys: 63 (10 frequent + 12 less-frequent + 41 singletons; verified by full-file census 2026-10-10).

## edges.jsonl

Top-level fields (presence across all 88 lines):

| field | type | optionality | notes |
|---|---|---|---|
| `from` | string | required (88/88) | source node id |
| `to` | string | required (88/88) | target node id |
| `rel` | string | required (88/88) | enum — vocabulary below |
| `attrs` | object | required (88/88) | always present |

Edge `attrs` keys:

| key | type | optionality | notes |
|---|---|---|---|
| `source` | string | required (88/88) | provenance path, e.g. `osint/05-osint.md` |
| `confidence` | string | required (88/88) | six-level scale — see below |
| `note` | string | optional (29/88) | free-text annotation |

`rel` vocabulary (26 distinct, counts):

`owns` 12, `competes_with` 9, `acquires_via` 7, `offers` 5, `amplifies` 3,
`leads` 2, `affiliated_with` 2, `threatens` 2, `has_finding` 26, `suggests` 2,
`reached_via` 2, `adjacent_to` 2,
`founded` 1, `cofounded` 1, `invested_in` 1, `likely_alt_of` 1, `operates` 1,
`prospecting` 1, `supports` 1, `evidences` 1, `includes` 1, `questions` 1,
`listed_in` 1, `missing_from` 1, `appeared_on` 1, `powers` 1.

### Confidence scale (edges)

Six-level scale, measured distribution over 88 edges:

| value | count |
|---|---|
| `confirmed` | 74 |
| `likely` | 5 |
| `plausible` | 2 |
| `speculative` | 2 |
| `argued` | 2 |
| `unverified` | 1 |

14 edges are below `confirmed` confidence.

**Data-quality anomaly (measured, not inferred):** 2 of 88 edges carry free-text
in `attrs.confidence` instead of a scale value:
- `"asymmetric wedge StrataPress cannot copy"` (1)
- `"paid-module capture opportunity"` (1)

These read as misfiled note content. Consumers must treat `confidence` as
`string` and handle non-scale values explicitly; do not assume enum membership.

## Validation

Checked 5 sample lines of each file against this schema (required fields present,
types match): nodes lines 1, 18, 36, 54, 72 → CONFORM; edges lines 1, 22, 44, 66,
88 → CONFORM. Full-file key census (all 72 + 88 lines) is the basis of the tables
above, generated 2026-10-10.
