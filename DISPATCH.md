# DISPATCH — zero-discretion procedure (Zack's order 2026-10-10)

The dispatcher decides. The operator executes. No judgment calls in between.

## The loop (event-driven, no timers)
1. Wake on the `fullsend-wave-done` hook (new `*.done.json` under `~/workspace/full-send/waves/organeyes-w*/`)
   or on any lane completion handoff.
2. Check for a hook-written plan: `waves/organeyes-w<N>/next-wave.json`. If it exists, follow it
   (reconcile its lanes against in-flight/dispatched first — kills duplicates). The hook plans,
   the main agent dispatches; both derive from the same DAG so they agree.
3. Otherwise run: `python3 ~/workspace/organeyes/dispatch.py next`
4. TWO-DRIVER RULE (2026-10-10): the main-chat agent also drives this machine.
   `dispatch-state.json` is the shared lock. On every wake, read it FIRST: if the ready set is
   already recorded as dispatched (by either driver), DO NOT re-spawn — verify only.
   Never race a spawn; the record step is the lock.
3. brief-lint every brief in `.ready` — `~/workspace/full-send/brief-lint.sh <brief>` must exit 0.
4. Spawn EXACTLY one subagent per `.ready` lane. Spawn message carries: the brief path
   (read in full), the Groq-only policy + re-read of `~/workspace/skills/groq/SKILL.md`
   (NOTE: `~/workspace/self_improvement/skill_improvement/SKILL_IMPROVEMENT.md` does not
   exist yet — the self-improvement framework names it as its overlay path
   (`objectives/skill_improvement/CURRENT.md` references it) but no run has materialized it.
   Do not reference it until it exists), the receipt path
   `~/workspace/full-send/waves/<wave>/<lane>.done.json`, and the instruction to sign with
   the FULL lane id and verify with `verify-receipt.sh` (must ACCEPT).
5. Record: `python3 dispatch.py record <wave> <lane...>`
6. Never spawn anything the script didn't list. Never skip anything it listed.

## How `dispatch.py` decides
- DAG: parsed from each work-order file's `## Prerequisites` section
  (`None`, comma lists like `A-10,A-12`, ranges like `A-01..A-19`).
- DONE: a receipt exists under `waves/organeyes-w*/` AND `~/workspace/bin/verify-receipt.sh`
  exits 0 on it (absolute path — the verifier binds `payload.wave` to the parent dir).
  Fail-closed: unverifiable = not done.
- READY: all prereq work orders done, not done itself, not already dispatched.
- Wave dirs: `organeyes-w<N>`, N increments. (`organeyes-w1a` is the historical manual wave 1.)

## Repairs
Mechanical receipt repairs (wrong lane/wave binding, never content changes) are allowed,
must preserve the original under `waves/<wave>/rejected/`, and must be logged in
`waves/<wave>/REPAIR-<lane>.md`. Content defects go back to a lane, not a repair.

## Standing policies carried on every dispatch
- 100% Groq calls. No DeepSeek, Gemini, NVIDIA, no silent fallback.
- Model behavior recorded in `~/workspace/model-behavior/LEDGER.md`.
- No credential values in chat, logs, or files.
- Forbidden Git ops: reset, stash, clean, checkout/switch --force, push --force, history rewriting.
- Commit finished work same-turn, selective staging.
