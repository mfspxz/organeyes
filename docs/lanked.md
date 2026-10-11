# Lanked — the sovereign professional-network graph

Lanked is Zack's own just-for-him LinkedIn: a personal CRM as a deterministic
graph, implemented as a plugin module (`src/lanked.rs`) inside OrganEyes. It
is deliberately **not** the org-mapping schema: it does not use the
org-mapping node/edge types, the closed 26-relation vocabulary, or the four
layers. Lanked is its own domain with its own schema, living alongside.

## Privacy

- The store is a **local JSON file** (`--db` path you choose). Private by default.
- This module **never makes network calls**. The rendered HTML is fully
  self-contained: no CDN, no external fonts, no fetches — it works offline.
  Sovereign means sovereign.
- `import-people` reads `~/memory/people/` (your own notes) into your own db.
  Nothing leaves the machine.

## Schema

### Nodes

- ID: `person:<slug>` or `org:<slug>`. Slugs are 1–64 chars, ASCII lowercase
  `a-z 0-9 -`, no leading/trailing dash; full id max 96 bytes. Immutable once
  assigned, never reused.
- `label`: display name. `role`: free text (people). `org_kind`: for orgs —
  `company` | `community` | `project`. `notes`: free text.

### Edges (the six Lanked-local relations — closed for v1)

| rel | from → to | meaning |
|---|---|---|
| `knows` | person → person | you know each other |
| `worked_with` | person → person | shipped something together |
| `collaborates_with` | person → person | actively collaborating now |
| `intro_via` | person → person | met through this person (warm edge) |
| `employs` | org → person | the org employs / is run by them |
| `member_of` | person → org | membership / affiliation |

Direction is significant. Endpoint kinds are enforced at link time
(`E`-style fail-closed: a bad triple is rejected, not coerced).

Each edge carries:

- `strength`: **declared** strength 1–5 (your own assessment, integer).
- `note`: source note — where the relationship came from.
- `created`: `YYYY-MM-DD` date first recorded. Immutable: re-linking the same
  `(from, rel, to)` triple **upserts** strength/note and keeps the original
  `created` date. One edge per triple, never duplicates.

### Interaction log

`{person_id, date, kind, notes?}` where kind is
`call` | `met` | `message` | `email` | `intro`. Appended via
`log-interaction`; `person_id` must be a person node. The log is the evidence
feed for tie strengths.

## Tie strength — the exact formula

`effective_strength(edge, as_of)` is computed exactly as follows (and
`src/lanked.rs::effective_strength` implements exactly this — if they ever
disagree, this doc wins and the code is the bug):

```
boost_i = for each interaction i with
            (i.person_id == edge.from OR i.person_id == edge.to)
            AND i.date <= as_of:
              +0.50  if (as_of - i.date) <= 30 days
              +0.25  if (as_of - i.date) <= 90 days
              +0.10  if (as_of - i.date) <= 365 days
              +0.00  otherwise
raw     = edge.strength + min(2.0, Σ boost_i)
result  = clamp(raw, 0, 5), rounded to 2 decimals
```

Notes:

- Declared strength is your judgment; recent contact is evidence the tie is
  alive. The tiers are coarse on purpose — this is a personal-CRM heuristic,
  not a model. No ML, no hidden weights.
- Interactions with **either** endpoint count: a warm tie is a property of the
  pair, not of one side.
- Future-dated interactions (`i.date > as_of`) are ignored.
- The `+2.0` cap keeps contact volume from overwhelming your declared
  assessment; the `0–5` clamp keeps the scale honest.
- For edges with an org endpoint, only the person endpoint can have
  interactions (the log rejects org ids), so org ties move only on the
  person's contact history.

## Warm path

`lanked path --from A --to B`: shortest person-to-person path found by BFS
over `knows` / `intro_via` / `worked_with` edges, traversed **undirected**
(a warm intro chain has no direction). Deterministic: neighbors are visited
in sorted id order, so the same graph always yields the same path regardless
of insertion order. Traversal never leaves person nodes. Prints hops annotated
with the relation used.

## CLI reference

```
organeyes lanked init --db net.json
organeyes lanked add-person --db net.json --slug mark-badgerow --name "Mark Badgerow" \
    [--role "Founder, Alpine Defense"] [--notes "..."]
organeyes lanked add-org --db net.json --slug alpine-defense --name "Alpine Defense" \
    --kind company|community|project [--notes "..."]
organeyes lanked link --db net.json --from person:a --to person:b --rel knows \
    --strength 1-5 --date YYYY-MM-DD [--note "..."]
organeyes lanked log-interaction --db net.json --person person:a --date YYYY-MM-DD \
    --kind call|met|message|email|intro [--notes "..."]
organeyes lanked import-people --db net.json [--index ~/memory/people/INDEX.md]
organeyes lanked path --db net.json --from person:a --to person:b
organeyes lanked render --db net.json --out lanked.html [--title T] [--actor who]
```

- `import-people` is best-effort: it parses the people INDEX.md
  (`- **Name** — \`path\` — description` lines) plus each page's frontmatter
  (`display_name`, `role`, `summary` → notes, truncated to 400 chars).
  Unparseable lines and unreadable pages are **skipped with a warning count**;
  one bad entry never fails the import. Reports
  `imported N (M already present, W warnings)`.
- `render` writes a self-contained HTML page (deterministic force-directed
  canvas layout, search box, click-for-detail card, edge thickness ∝ effective
  strength) **plus** `<out>.receipt.json`: the fixed-shape envelope
  (`lanked-receipt/1`: title, actor, UTC timestamp, code version, input-graph
  sha256 digest, node/edge/interaction counts). Same boring shape every time,
  mirroring `board.rs` — unsigned by design.

## Dates

Validated `YYYY-MM-DD` with real calendar checks (leap years handled),
hand-rolled, no chrono dependency. Day arithmetic uses days-from-civil.

## What Lanked is not

- Not a contact sync, not a social network client, not a scraper. There is no
  import from LinkedIn/Google and there never will be in this module — entries
  are deliberate, like the rest of the system.
- Not org-mapping. If you need the four-layer sourced-facts map, that's
  `organeyes ingest/query/board`. Lanked is the operator's own relationship
  memory.
