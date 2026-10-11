# Seed inventory — RFC-001 referenced files (work order A-04)

Verified 2026-10-10. Every path below is referenced by `RFC-001-organeyes.md`;
existence and byte size were checked on disk. Missing files are listed as
BLOCKERs at the bottom. Sizes are bytes (`stat -c%s`).

## Core seed set (mission-critical)

| Path | Bytes | Status |
|---|---|---|
| `/home/hatch/workspace/organeyes/RFC-001-organeyes.md` | 14539 | PRESENT |
| `/home/hatch/workspace/growth-agency/graph/nodes.jsonl` | 17234 | PRESENT |
| `/home/hatch/workspace/growth-agency/graph/edges.jsonl` | 15575 | PRESENT |
| `/home/hatch/workspace/growth-agency/graph/GRAPH.md` | 4533 | PRESENT |
| `/home/hatch/workspace/growth-agency/graph/build-graph.py` | 29265 | PRESENT |
| `/home/hatch/workspace/proof-ledger/RECEIPT-ENVELOPE.md` | 8884 | PRESENT |

Seed graph sanity: `nodes.jsonl` = 72 valid JSON lines, `edges.jsonl` = 88 valid
JSON lines — matches RFC-001 §1 ("72 nodes, 88 edges"). `build-graph.py` is the
recorded source of truth; `GRAPH.md` documents the 6-level confidence scale.

## Other RFC-referenced paths

| Path | Bytes | Status | Note |
|---|---|---|---|
| `/home/hatch/workspace/wreck/NOTES-orgmap-agency.md` | 2709 | PRESENT | overlap note, §3 |
| `/home/hatch/workspace/organeyes/src/store.rs` | 10613 | PRESENT | stale build (tag `stale/agent-build-2026-10-10`) |
| `/home/hatch/workspace/organeyes/src/model.rs` | 8047 | PRESENT | stale build |
| `/home/hatch/workspace/organeyes/src/query.rs` | 12855 | PRESENT | stale build |
| `/home/hatch/workspace/organeyes/src/analytics.rs` | 13314 | PRESENT | stale build |
| `/home/hatch/workspace/organeyes/src/board.rs` | 10506 | PRESENT | stale build |
| `/home/hatch/workspace/organeyes/src/finding_log.rs` | 5195 | PRESENT | stale build |
| `/home/hatch/workspace/organeyes/src/judge.rs` | 9725 | PRESENT | stale build |
| `/home/hatch/workspace/organeyes/src/main.rs` | 16660 | PRESENT | stale build |
| `/home/hatch/workspace/organeyes/orgmap.db.json` | 48134 | PRESENT | seed DB, pre-rename |
| `/home/hatch/workspace/full-send/brief-lint.sh` | 4031 | PRESENT | intake format tooling, §4 |
| `/home/hatch/workspace/bin/sign-receipt.sh` | 2794 | PRESENT | receipt signing, §4 |

## BLOCKERs

None for the core seed set.

- `/home/hatch/workspace/organeyes/organeyes.db.json` — MISSING, but the RFC
  says "rename to `organeyes.db.json` when convenient" (§3): an optional rename,
  not a required file. Not a blocker; `orgmap.db.json` exists as the seed.

## Groq cross-check (completeness review, model: qwen/qwen3.8-27b)

All RFC path references were extracted via grep and reviewed by a Groq model
against this inventory. It flagged 7 references not in the table above; all
were checked on disk:

| Reference | RFC context | On disk? | Verdict |
|---|---|---|---|
| `~/workspace/skills/deepseek/` | §3 AI-judgment providers | EXISTS (dir) | not a seed file |
| `~/workspace/skills/groq/` | §3 AI-judgment providers | EXISTS (dir) | not a seed file |
| `~/workspace/skills/ai-router/` | §3 AI-judgment providers | EXISTS (dir) | not a seed file |
| `~/workspace/full-send/waves/` | §4 receipt destination | EXISTS (dir) | not a seed file |
| `~/workspace/organeyes/demo/` | §5 (superseded G-granule) | MISSING | future build artifact, not a seed file; §5 superseded by work-orders/MANIFEST.md |
| `~/ledger/` | G-05 hash-chain format | EXISTS (dir) | format reference: `~/ledger/LEDGER-RULES.md` + `ledger.py` present |
| `~/.cargo/bin` | §3 Rust toolchain | EXISTS (dir) | toolchain path, not a seed file |

Model output was used only as a review checklist; every verdict above was
verified deterministically on disk. Model output did not mutate this inventory.
