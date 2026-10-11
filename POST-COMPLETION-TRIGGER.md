# OrganEyes post-completion trigger

Standing order from Zack (2026-10-10 ~15:35 PDT):

> As soon as the OrganEyes build is finished, run it a few rounds over
> everything we have here — the whole suite.

## What "finished" means

All 151 atomic work orders in work-orders/ driven to ACCEPTED per
`~/workspace/dispatch-fabric/work-order/LIFECYCLE-CONTRACTS.md`
(not worker-"done", not committed-unverified). Current state at trigger
creation: 35 dispatched (dispatch-state.json) — NOT finished.

## What "a few rounds over the whole suite" means

Once finished, dogfood OrganEyes against the full estate:

1. Ingest the agency graph (`~/workspace/growth-agency/graph/`) — standing
   agency order, MEMORY.md.
2. Build org-maps for the whole repo suite (the ~40 repos touched/created),
   four layers each (human / technical / jurisdictional / market).
3. Run the analytic battery (leverage chains, blast radius, gaps, friction,
   articulation points) per map; log findings to the finding chain.
4. Apply the rigor-audit findings to OrganEyes' own outputs (standing order):
   trinary claim discipline, falsification ledger, receipt envelopes.
5. Repeat 2–4 for at least 3 rounds; each round must change the maps or the
   analytics (a no-delta round is a signal, not a success — investigate).

## Firing

This trigger is armed. When the OrganEyes coordinator reports all work orders
ACCEPTED, the main agent dispatches the whole-suite rounds. No timer polls —
fire on the completion handoff/event only.
