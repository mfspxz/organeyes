# Contract — Groq integration (work order G-01)

Integration surface of the installed Groq skill, as read from
`~/workspace/skills/groq/` on 2026-10-10. OrganEyes model policy is
**100% Groq** for every model invocation: no DeepSeek, no Gemini, no NVIDIA,
no cross-provider fallback. No credential values are recorded in this file
(raw key never leaves the authd surrogate exchange).

## Skill manifest

- Skill name: `groq` — "Use Groq when the user asks for Groq or this provider's API."
- Skill file: `~/workspace/skills/groq/SKILL.md`
- CLI: `~/workspace/skills/groq/bin/groq.py` (Python 3, stdlib `urllib` only)
- Connector id: `custom.groq` (user-connected credential, already stored)

## Auth model

- Auth goes through the authd surrogate exchange: the CLI calls
  `add_surrogate_to_request(req, "custom.groq", allowed_hosts=("api.groq.com",))`
  from `/opt/hatch/skills/skill-creator/bin/dynamic_credentials.py`; only
  `hsurr:*` surrogate values are sent, and only to `api.groq.com`.
- The raw API key is never visible to the caller, never printed, never logged,
  never persisted. Nothing in the skill collects a key.
- JSON responses must be read via `read_json_response(resp)` from the same
  helper (not `resp.read()` directly).
- On 401/403: first check the request actually attached the credential (a
  request built without the helpers carries nothing and looks exactly like a
  bad token); only then call `credentials.request_api_access` with `reconnect`.
  Never ask the user for a key. Secret freeze stands — no independent rotation.

## Transport quirks (verified 2026-10-10)

- Groq's API sits behind Cloudflare bot protection. Requests MUST carry a
  browser-like `User-Agent` or Cloudflare returns error 1010 before the request
  reaches Groq. The bundled CLI sets:
  `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36`
- Authenticated requests are restricted to `api.groq.com` only.
- Endpoint base: `https://api.groq.com/openai/v1` (OpenAI-compatible).

## CLI surface

```
groq.py models                      # list available models (live catalog)
groq.py chat "prompt" [--model ID] [--system TEXT] [--max-tokens N]
```

- `models`: `GET /models`, prints sorted model ids. **Model ids must come
  from this live catalog — never guessed.**
- `chat`: `POST /chat/completions` with `{model, messages, max_tokens}`.
  Default model `qwen/qwen3.8-27b`, default `max_tokens` 512.
  The CLI strips `<think>...</think>` blocks (reasoning-model CoT leaks)
  before printing.

## Live catalog (2026-10-10, from `groq.py models`)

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

## Usage rules for OrganEyes lanes

1. Every lane that needs model judgment calls Groq and only Groq via this CLI.
2. Deterministic inspection lanes should prefer direct execution (shell/Rust)
   over burning provider calls to narrate what the machine can prove.
3. Record per-lane in receipts: provider used, model id (from live catalog),
   and observed behavior — or `direct` when no model call was made.
4. Model output NEVER mutates authoritative facts directly: outputs land in
   Diligence Court as hypotheses/claims with provenance, or feed deterministic
   code paths; they do not write the store.
5. Observed behavior (not spec-sheet claims) is appended to
   `~/workspace/model-behavior/LEDGER.md` and consulted for routing.

## Credential inspection (work order G-02; re-verified 2026-10-10, wave organeyes-w3, lane organeyes-g-02-groq-credentials-inspect)

Present/absent only. No credential value appears in any file, log, or output.
Inspection method: name-only checks (`compgen -e`, filename globs, authd
surrogate boolean); no value was printed, logged, or written anywhere.

- Connector `custom.groq`: **present** (user-connected, already stored).
  `dynamic_credential_entry("custom.groq")` returned a valid `hsurr:` surrogate.
- Surrogate helper `/opt/hatch/skills/skill-creator/bin/dynamic_credentials.py`:
  **present**.
- Key file on disk (`~/workspace/keys/GROQ*`): **absent by design** — nothing
  in the skill collects, writes, or reads a key file; the skill refuses to
  ask for one.
- `GROQ*` environment variables: **absent**.
- Functional proof: `groq.py models` exits 0 and returns the live 12-model
  catalog (same list as above) — the request carried the credential through
  the authd surrogate exchange to `api.groq.com` and was accepted. No raw key
  was visible, printed, logged, or persisted at any point.
- Secret freeze stands: no rotation performed, none authorized.

Lane policy check: this inspection was pure deterministic execution (shell +
doc edit). No model call was needed, so the 100%-Groq policy is satisfied
vacuously; no DeepSeek/Gemini/NVIDIA was touched.
