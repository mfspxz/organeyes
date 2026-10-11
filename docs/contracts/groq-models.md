# Groq live model catalog — retrieved list

Retrieved: 2026-10-10T20:42:26Z (UTC)
Source: `GET https://api.groq.com/openai/v1/models` via the Groq skill CLI
(`~/workspace/skills/groq/bin/groq.py models`), authd surrogate exchange,
`custom.groq` credential. Live catalog, not guessed.

## Model IDs (12, sorted)

- allam-2-7b
- canopylabs/orpheus-arabic-saudi
- canopylabs/orpheus-v1-english
- meta-llama/llama-prompt-guard-2-22m
- meta-llama/llama-prompt-guard-2-86m
- openai/gpt-oss-120b
- openai/gpt-oss-20b
- openai/gpt-oss-safeguard-20b
- qwen/qwen3.6-27b
- qwen/qwen3.8-27b
- whisper-large-v3
- whisper-large-v3-turbo

## Notes

- Lane default remains `qwen/qwen3.8-27b` (present in this catalog).
- This list is a point-in-time snapshot; lanes must re-check the catalog
  rather than hard-coding IDs from this file.
- `whisper-large-v3*` are speech models, not chat targets.
- `llama-prompt-guard-2-*` are guard models.

---

## G-04 selection — strongest suitable model for coding/reasoning

Selected: 2026-10-10T~20:55Z (UTC)
Method: filtered the 12-model catalog to chat-capable candidates, then ran a live
codegen probe via the skill CLI (`groq.py chat`, browser UA, authd surrogate).

### Candidates considered
- `openai/gpt-oss-120b` — 120B open-weight, largest chat model in catalog
- `openai/gpt-oss-20b` — smaller sibling
- `qwen/qwen3.8-27b` — existing lane default
- `qwen/qwen3.6-27b`
- Excluded: `whisper-large-v3*` (speech), `llama-prompt-guard-2-*` (guard),
  `canopylabs/orpheus-*` (TTS), `openai/gpt-oss-safeguard-20b` (safety),
  `allam-2-7b` (7B, too small for "strongest").

### Probe
Task: "Write a Python function is_prime(n) ... Output ONLY the function code."
Correctness harness: 11 cases incl. n<2, evens, 97, 2^31-1 (Mersenne prime), 2^31.

| model | correct | CoT leak | verdict |
|---|---|---|---|
| openai/gpt-oss-120b | yes (11/11) | no | **SELECTED** |
| qwen/qwen3.8-27b | yes (11/11) | no | fallback / fast default |
| openai/gpt-oss-20b | yes (11/11) | no | acceptable |
| qwen/qwen3.6-27b | no (exec fail, unicode artifact) | **yes** (`<think>` block) | DISQUALIFIED |

All four responded in ~2-3s each. gpt-oss-120b additionally used the 6k±1 wheel
optimization, indicating stronger algorithmic reasoning, with clean output.

### Decision
- **Primary for coding/reasoning judgment points: `openai/gpt-oss-120b`.**
- **`qwen/qwen3.8-27b` retained** as the fast lane default for simple generations
  (measured clean twice: this probe + G-01's echo/JSON probes).
- `qwen/qwen3.6-27b` is disqualified for agentic use until its CoT leak is resolved.

### Standing rules
- Point-in-time selection; lanes re-check the catalog rather than hard-coding.
- Model output is advisory only — it never mutates authoritative facts (G boundary).
- Every model call is 100% Groq; behavior is recorded in `~/workspace/model-behavior/LEDGER.md`,
  not assumed from spec sheets.

---

## G-05 selection evidence — catalog entries + capabilities (audit record)

Recorded: 2026-10-10T21:01Z (UTC), lane organeyes-g-05-model-selection-evidence.
Source: `GET https://api.groq.com/openai/v1/models` via skill CLI
(`~/workspace/skills/groq/bin/groq.py models`) plus a raw JSON dump through the
same authd-surrogate path (`custom.groq`). The endpoint returns per-model
capability fields — `context_window`, `max_completion_tokens`,
`input_modalities`, `output_modalities`, `owned_by`, `hugging_face_id`,
`active` — i.e. this evidence is measured from the provider, not spec sheets.
All 12 models report `active: true`.

### Capability table (point-in-time)

| model | owner | context_window | max_completion_tokens | in → out | HF id |
|---|---|---|---|---|---|
| openai/gpt-oss-120b | OpenAI | 131072 | 65536 | text → text | openai/gpt-oss-120b |
| openai/gpt-oss-20b | OpenAI | 131072 | 65536 | text → text | openai/gpt-oss-20b |
| openai/gpt-oss-safeguard-20b | OpenAI | 131072 | 65536 | text → text | openai/gpt-oss-safeguard-20b |
| qwen/qwen3.8-27b | Alibaba Cloud | 131072 | 16384 | text,image → text | null |
| qwen/qwen3.6-27b | Alibaba Cloud | 131072 | 16384 | text,image → text | Qwen/Qwen3.6-27B |
| allam-2-7b | SDAIA | 4096 | 4096 | text → text | ALLaM-AI/ALLaM-2.0-7B-Instruct |
| canopylabs/orpheus-v1-english | Canopy Labs | 4000 | 50000 | text → speech | null |
| canopylabs/orpheus-arabic-saudi | Canopy Labs | 4000 | 50000 | text → speech | null |
| meta-llama/llama-prompt-guard-2-86m | Meta | 512 | 512 | text → text | null |
| meta-llama/llama-prompt-guard-2-22m | Meta | 512 | 512 | text → text | null |
| whisper-large-v3 | OpenAI | 448 | 448 | audio → transcription | openai/whisper-large-v3 |
| whisper-large-v3-turbo | OpenAI | 448 | 448 | audio → transcription | openai/whisper-large-v3-turbo |

### What this corroborates about the G-04 selection
- `openai/gpt-oss-120b` has the largest usable reasoning envelope of any chat
  model in the catalog (128k context, 64k max completion) — capability evidence
  consistent with selecting it as primary for coding/reasoning judgment points.
- `qwen/qwen3.8-27b` (128k ctx / 16k completion, text+image input) is a
  legitimate fast default; `qwen/qwen3.6-27b` has an identical capability
  envelope, so its disqualification is purely behavioral (CoT `<think>` leak,
  G-04 probe), not capability-based. Documented explicitly so no lane
  re-selects it on spec-sheet grounds alone.
- Modality fields confirm the G-03 exclusions: whisper (audio→transcription),
  orpheus (text→speech), prompt-guard (512-token guard) are not chat targets.

### Call log for this lane (100% Groq, $0)
- `groq.py models` — catalog re-fetch, 12 IDs, exit 0.
- Raw `GET /openai/v1/models` via authd surrogate — capability fields dump, 12 entries.
- No DeepSeek/Gemini/NVIDIA touched; no fallback; no credential values printed or logged.
