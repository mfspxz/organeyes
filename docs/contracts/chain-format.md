# Chain format contract — OrganEyes finding log

**Status:** contract. **Rule: OrganEyes MUST reuse this format, never invent a second chain.**

## 1. What `~/ledger/ledger.py` actually is (and is NOT)

`ledger.py` is a **seq-chained append-only JSONL log, NOT a hash chain.** It has no
`_prev_hash`, no digest computation. Its tamper-resistance comes from flock-locked
appends and monotonic `seq` assignment, not cryptography.

Canonical `ledger.py` record fields (callers may add more; these are the
conventional vocabulary — `verdict` is the trinary `proven`/`disproven`/`unknown`):

| Field | Meaning |
|---|---|
| `ts` | UTC ISO-8601 timestamp, assigned at append time if absent |
| `seq` | 1-based sequence number, assigned under an exclusive flock (line count + 1) |
| `actor` | who acted (e.g. `lucidota`, `zackary`) |
| `device` | originating device/chat surface |
| `chat` | chat id or name |
| `type` | entry type (`guardrail`, `action`, `decision`, `observation`, `chat_verbatim`, …) |
| `summary` | one-line summary |
| `detail` | long-form detail |
| `verdict` | trinary: `proven` / `disproven` / `unknown` |
| `refs` | references (paths, urls) |

Rotation rule: the helper refuses writes at ≥10 GB per file (`ledger-NNNN.jsonl`).

### 1.1 Exact serialization (gaps closed 2026-10-10, F-01 — read from the code)

- **Encoder:** `json.dumps(entry)` with **defaults** — `ensure_ascii=True`
  (non-ASCII is `\uXXXX`-escaped on disk) and default separators `", "` / `": "`
  (note the spaces). Ledger bytes are NOT compact-canonical; do not confuse this
  with the §2.3 hash-chain canonicalization (raw UTF-8, no spaces).
- **Line framing:** one record per line, `"\n"`-terminated, file opened in
  `a+` (O_APPEND) with `fsync()` per append.
- **Field order:** caller dict insertion order is preserved. Auto-assigned `ts`
  (`entry.setdefault("ts", …)`) is inserted BEFORE `seq`; `seq` is assigned last,
  so `seq` is always the final key on records the helper timestamps.
- **`ts` format:** `datetime.now(timezone.utc).isoformat()` →
  e.g. `2026-10-10T19:42:27.123456+00:00` (numeric `+00:00` offset, microseconds
  included, never `Z`). A caller-supplied `ts` is passed through **unvalidated**
  — no normalization, no parse check.
- **`seq` counting:** `sum(1 for _ in f) + 1` — counts EVERY line including blank
  ones, per-file, 1-based, computed under an exclusive `flock` so concurrent
  agents cannot mint duplicate seq numbers (proven under fleet bursts).
- **File selection:** `ledger-NNNN.jsonl`, zero-padded 4-digit `NNNN` from `0001`;
  when the active file is ≥ 10 GiB (`10 * 1024**3` bytes) the writer advances to
  `N+1` and retries.
- **CLI surface:** `ledger.py '<json entry>'` → prints
  `ok seq=<seq> file=ledger-<NNNN>.jsonl size=<bytes>` on success; usage error
  exits 2.
- **Operational note (not part of the record format):** after each append the
  helper best-effort spawns `~/workspace/system/ledger-sync.py` in the
  background (watermarked, idempotent, throttled to one spawn per 90 s) to keep
  the D1 mirror live; all errors swallowed — the push can never break the local
  append.

### 1.2 What OrganEyes finding records inherit from this

Finding records reuse the field vocabulary (`ts`, `actor`, `type`, `summary`,
`detail`, `verdict`, `refs`) and the JSONL one-record-per-line framing, but the
**chain fields** (`_seq`, `_prev_hash`, `_record_hash`) and the **byte encoding**
follow §2 exactly — including §2.3's compact raw-UTF-8 canonicalization, which
deliberately differs from ledger.py's default `json.dumps`. The two formats
share vocabulary, not bytes.

## 2. The canonical HASH-chain format: `integrity.append_chained`

Reference implementation: `~/workspace/compute/integrity.py::append_chained`.
Rust reference: `pl::canon` (parity pinned — see canonicalization below).
Used by: `falsification.jsonl`, `executions.jsonl`, and every chained log.

### 2.1 Fields added to each record on append

| Field | Meaning |
|---|---|
| `_seq` | 0-based sequence = number of existing lines in the file |
| `_prev_hash` | `_record_hash` of the previous chained record, or the genesis anchor |
| `_record_hash` | `sha256_hex(f"{_prev_hash}:{_seq}:{_canonical(_strip_meta(record))}")` |

`_strip_meta` removes every key starting with `_` (meta prefix) before hashing, so
the chain fields themselves are not part of the digest.

### 2.2 Genesis anchors

- Empty file → `_prev_hash = "GENESIS:empty"`.
- File with a legacy unchained prefix → `_prev_hash = "GENESIS:sha256:" + sha256_hex(raw prefix bytes including trailing newline)`.
- Unchained records are legal ONLY before the chain starts (they become the genesis
  anchor); an unchained record after chaining begins fails verification.

### 2.3 Canonicalization (byte-identical across Python and Rust)

`_canonical(obj) = json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False)`

- Keys sorted, no whitespace, **raw UTF-8** (NOT `\uXXXX`-escaped). This matches
  Rust `serde_json::to_string` byte-for-byte (parity decision wave-37).
- Legacy records (chained before commit `c206bfd`, 2026-10-08) used
  `ensure_ascii=True`; `verify_chain` is migration-aware and accepts both.

### 2.4 Normalization before hashing (fail-closed)

- Floats → `{"$float": repr(f)}` (LEDGER-FLOAT-1 / ADR-FLOAT-1).
- Out-of-i64-range integers are **rejected** (PL-REQ-019) — append fails, never silently.
- Concurrency: file lock held; the tail is walked backwards to find the last
  chained head, so a corrupt/unchained tail line cannot break the chain.

### 2.5 Verification (`verify_chain`)

Returns `(True, -1)` if every record checks out, else `(False, <1-based line
number of first bad record>)`. Checks per record: `_seq == line_index`,
`_prev_hash` matches the previous `_record_hash` (or the genesis anchor), and
`_record_hash` recomputes. A file with no chained records verifies as
`(True, -1)` — use `chain_info()` to test whether a chain is actually present.
Reads run under a shared lock so a racing append cannot hand over a torn tail.

### 2.6 Worked example

Record (user fields): `{"actor":"organeyes","summary":"ingest agency graph","ts":"2026-10-10T12:40:00+00:00"}`
First record in an empty file → `_seq = 0`, `_prev_hash = "GENESIS:empty"`.

```
canonical : {"actor":"organeyes","summary":"ingest agency graph","ts":"2026-10-10T12:40:00+00:00"}
payload   : GENESIS:empty:0:{"actor":"organeyes","summary":"ingest agency graph","ts":"2026-10-10T12:40:00+00:00"}
_record_hash = sha256_hex(payload) = e201fd4aa93ecd3910bea5568cb56c5c631e17e4dab40fa4da74784f49346749
```

Written line: the user fields plus `_seq:0`, `_prev_hash:"GENESIS:empty"`,
`_record_hash:"e201fd4a…"`, serialized with the same canonicalization + `"\n"`.

## 3. What OrganEyes MUST do

1. Implement §2 byte-identically in Rust (`finding_log.rs`): same field names,
   same `GENESIS:` anchors, same canonicalization (raw UTF-8, sorted keys,
   compact separators), same `"{prev}:{seq}:{canonical}"` payload, SHA-256 hex.
2. Reuse the `ledger.py` field vocabulary (`ts`, `actor`, `type`, `summary`,
   `detail`, `verdict`) for the user-facing part of each finding record.
3. Do NOT invent a second chain format, a second canonicalization, or a second
   genesis convention. If the Rust implementation ever diverges, the Python
   `verify_chain` is the arbiter.
