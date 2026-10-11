#!/usr/bin/env python3
"""Deterministic dispatcher for OrganEyes work orders.

Zero discretion: reads the dependency DAG from the work-order files'
Prerequisites sections plus verified receipts on disk, and outputs exactly
which lanes are ready to dispatch. The operator (human or agent) runs this
and spawns EXACTLY what it lists — nothing more, nothing less.

Usage:
  dispatch.py next                  -> JSON {wave, ready[], in_flight[], blocked, done}
  dispatch.py record <wave> <lane>... -> mark lanes dispatched
  dispatch.py status                -> human-readable summary

A lane is DONE only if a receipt exists under waves/organeyes-w*/ AND
~/workspace/bin/verify-receipt.sh exits 0 on it (fail-closed).
"""
import glob
import json
import os
import re
import subprocess
import sys

REPO = os.path.expanduser("~/workspace/organeyes")
WO_DIR = os.path.join(REPO, "work-orders")
WAVES_DIR = os.path.expanduser("~/workspace/full-send/waves")
STATE_PATH = os.path.join(REPO, "dispatch-state.json")
VERIFY = os.path.expanduser("~/workspace/bin/verify-receipt.sh")

WO_RE = re.compile(r"([A-H])-(\d+)")
RANGE_RE = re.compile(r"([A-H])-(\d+)\.\.([A-H])-(\d+)")


def parse_prereqs(text):
    m = re.search(r"## Prerequisites\s*\n+(.*?)(?=\n## |\Z)", text, re.S)
    if not m:
        return []
    sec = m.group(1)
    if re.search(r"^\s*None", sec):
        return []
    ids = []
    for r in RANGE_RE.finditer(sec):
        s1, n1, s2, n2 = r.group(1), int(r.group(2)), r.group(3), int(r.group(4))
        assert s1 == s2, f"cross-stream range unsupported: {r.group(0)}"
        ids += [f"{s1}-{n:02d}" for n in range(n1, n2 + 1)]
    sec2 = RANGE_RE.sub("", sec)
    ids += [f"{g1}-{int(g2):02d}" for g1, g2 in WO_RE.findall(sec2)]
    return list(dict.fromkeys(ids))


def load_orders():
    orders = {}
    for path in sorted(glob.glob(os.path.join(WO_DIR, "[A-H]", "*.md"))):
        if os.path.basename(path) == "MANIFEST.md":
            continue
        stream = os.path.basename(os.path.dirname(path))
        nn, slug = os.path.basename(path)[:-3].split("-", 1)
        text = open(path).read()
        orders[f"{stream}-{nn}"] = {
            "stream": stream, "nn": nn, "slug": slug,
            "lane": f"organeyes-{stream.lower()}-{nn}-{slug}",
            "path": path,
            "prereqs": parse_prereqs(text),
        }
    return orders


def verified_receipts():
    done = set()
    for d in sorted(glob.glob(os.path.join(WAVES_DIR, "organeyes-w*"))):
        for rp in sorted(glob.glob(os.path.join(d, "*.done.json"))):
            lane = os.path.basename(rp)[: -len(".done.json")]
            try:
                r = subprocess.run([VERIFY, rp], capture_output=True, timeout=60)
            except Exception:
                continue
            if r.returncode == 0:
                done.add(lane)
    return done


def load_state():
    if os.path.exists(STATE_PATH):
        return json.load(open(STATE_PATH))
    return {"dispatched": [], "waves": {}}


def next_wave_dir():
    nums = []
    for d in glob.glob(os.path.join(WAVES_DIR, "organeyes-w*")):
        m = re.search(r"organeyes-w(\d+)", os.path.basename(d))
        if m:
            nums.append(int(m.group(1)))
    return f"organeyes-w{max(nums, default=1) + 1}"


def compute(orders, done, dispatched):
    def wo_done(wo_id):
        o = orders.get(wo_id)
        return o is not None and o["lane"] in done
    ready, inflight, blocked = [], [], 0
    for oid in sorted(orders):
        o = orders[oid]
        if o["lane"] in done:
            continue
        if o["lane"] in dispatched:
            inflight.append(o["lane"])
            continue
        if all(wo_done(p) for p in o["prereqs"]):
            ready.append({"lane": o["lane"], "brief": o["path"]})
        else:
            blocked += 1
    return ready, inflight, blocked, len(done)


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "next"
    orders = load_orders()
    done = verified_receipts()
    state = load_state()
    dispatched = set(state["dispatched"])

    if cmd == "next":
        ready, inflight, blocked, ndone = compute(orders, done, dispatched)
        print(json.dumps({
            "wave": next_wave_dir(),
            "ready": ready,
            "in_flight": sorted(inflight),
            "blocked": blocked,
            "done": ndone,
            "total": len(orders),
        }, indent=1))
    elif cmd == "record":
        wave, lanes = sys.argv[2], sys.argv[3:]
        state["dispatched"] = sorted(set(state["dispatched"]) | set(lanes))
        state["waves"].setdefault(wave, [])
        for l in lanes:
            if l not in state["waves"][wave]:
                state["waves"][wave].append(l)
        json.dump(state, open(STATE_PATH, "w"), indent=1)
        print(f"recorded {len(lanes)} lanes in {wave}")
    elif cmd == "status":
        ready, inflight, blocked, ndone = compute(orders, done, dispatched)
        print(f"orders={len(orders)} done={ndone} in_flight={len(inflight)} "
              f"ready={len(ready)} blocked={blocked}")
        if ready:
            print("ready: " + ", ".join(r["lane"] for r in ready))
    else:
        sys.exit(f"unknown command: {cmd}")


if __name__ == "__main__":
    main()
