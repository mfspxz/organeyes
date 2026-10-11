# Contract: brief-lint.sh input requirements

Source of truth: `~/workspace/full-send/brief-lint.sh` (read 2026-10-10).
Purpose: pre-dispatch checker for full-send lane briefs. A failure blocks
dispatch until fixed. Born 2026-10-08 after the 20:51Z incident
(a brief effectively authorized `git reset --hard`, vaporizing uncommitted work).

## Invocation

```
~/workspace/full-send/brief-lint.sh <brief-file> [...]
```

Exit 0 = clean (`LINT OK`). Exit 1 = forbidden op found or required section
missing. Multiple files accepted; any failure fails the whole run.

## Check 1 — required section (fatal if missing)

The brief MUST contain a heading matching (case-insensitive):

```
FORBIDDEN[ -]GIT[ -]OPS
```

i.e. `FORBIDDEN GIT OPS`, `FORBIDDEN-GIT-OPS`, etc. Copy the section verbatim
from `~/workspace/full-send/LANE-BRIEF-TEMPLATE.md`.

## Check 2 — forbidden ops as actionable instructions

Each line is first tested against the prohibitive-word regex (case-insensitive).
Lines that match are SKIPPED (treated as prohibitions, not instructions):

```
NEVER | FORBIDDEN | Do not | don't (don.t) | Must not | Prohibited | Banned
| word-boundary "No"/"no"
| Blocks? | Intercepts? | Prevents? | "Guards? against"
```

Lines that do NOT match a prohibitive word are then scanned for these patterns
(case-SENSITIVE — lowercase `git` only), each with its reason:

| Pattern | Reason |
|---|---|
| `git[[:space:]]+reset` | destroys uncommitted work across the whole tree (20:51Z incident) |
| `git[[:space:]]+stash` | moves work out of the tree where concurrent lanes can lose it |
| `git[[:space:]]+clean[[:space:]].*-[a-zA-Z]*f` | deletes untracked files (fixtures/evidence/WIP are untracked by design) |
| `git[[:space:]]+(checkout\|switch)[[:space:]].*--force` | overwrites local modifications without asking |
| `git[[:space:]]+(checkout\|switch)[[:space:]]+-[a-zA-Z]*f` | same, `-f` short flag |
| `git[[:space:]]+push[[:space:]].*--force` | rewrites shared history; other checkouts diverge irrecoverably |
| `git[[:space:]]+push[[:space:]]+-[a-zA-Z]*f` | same, `-f` short flag |
| `git[[:space:]]+rebase` | rewrites history; falsification/ledger history is append-only |
| `git[[:space:]]+commit[[:space:]].*--amend` | rewrites the last commit on a shared branch |
| `git[[:space:]]+filter-branch` | rewrites history; append-only |
| `git[[:space:]]+filter-repo` | rewrites history; append-only |
| `(^|[^a-zA-Z])BFG([^a-zA-Z]|$)` | rewrites history; append-only |

A match on a non-prohibitive line emits:
`LINT FAIL: <file>:<lineno>: forbidden op [<pattern>] — <reason>` plus the
first 120 chars of the offending line.

## Generation rules (so briefs pass first time)

1. ALWAYS include the `## FORBIDDEN GIT OPS` section copied from the template.
2. EVERY line that names a forbidden op must also contain a prohibitive word
   (`NEVER`, `FORBIDDEN`, `Do not`, `don't`, `Must not`, `Prohibited`,
   `Banned`, or standalone `No`). The template phrases every op-mentioning
   line this way — follow it.
3. Never write an actionable instruction containing e.g. `git reset`,
   `git stash`, `git clean -f`, `git checkout --force`, `git push --force`,
   `git rebase`, `git commit --amend`, `git filter-branch`, `git filter-repo`,
   or `BFG` without a prohibitive word on the same line.
4. Prefer positive instructions ("commit finished work same-turn with selective
   staging") over naming the forbidden op at all.
5. Known trade-off (documented in the script): bare word-boundary `no` is in
   the skip list, so a contrived line like "there is no reason not to run git
   reset" slips past — the linter is a tripwire against accidental
   authorization, not an adversarial parser. Do not rely on clever phrasing;
   use explicit prohibitive words.
6. The defensive verbs (`Blocks`, `Intercepts`, `Prevents`, `Guards against`)
   exist so a brief FOR a guardrail lane can describe the guard without
   failing its own linter.
