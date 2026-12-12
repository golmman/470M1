#!/usr/bin/env python3
"""speed plan2 gates from the booked readings; no new runs.

Gate 1 correctness, 2 same search, 3 host/pin, 4 profile, 5 A/A (not run: no
candidate), 6 keep (V2 negative), 7 rows (the re-baseline is booked).
"""

import json
import math
import sys
from pathlib import Path

m = Path(sys.argv[1])
load = lambda p: json.loads((m / p).read_text())
gm = lambda xs: round(math.exp(sum(map(math.log, xs)) / len(xs)), 4) if xs else None


def row(name):
    s = load(f"{name}/summary.json")
    c = load(f"{name}/claims.json")
    r = load(f"{name}/results.json")["rows"]
    cells = s["cells"]
    full = lambda side: sum(1 for x in cells if x[side]["found"] == len(x[side]["walls_s"])
                            and x[side]["found"] > 0)
    # Each side's found runs must share their counters: the one-thread rows are
    # deterministic; the threaded rows are read as coverage only (PD2).
    stable = {}
    for cell in cells:
        for side in ("ref", "cand"):
            seen = {(x.get("mate"), x.get("nodes"), x.get("child_evals"),
                     x.get("expansions"))
                    for x in r if x["id"] == cell["id"] and x["side"] == side
                    and x["found"]}
            stable[f"{cell['id']}:{side}"] = len(seen) <= 1
    out = {
        "geomean": s["geomean"], "claimed": len(s["claimed"]),
        "coverage": s["coverage"], "unstable": s["unstable"],
        "censored": s["censored"], "cand_found_cells": full("cand"),
        "ref_found_cells": full("ref"), "cells": len(cells),
        "cand_threads_seen": sorted({x.get("config_threads") for x in r
                                     if x["side"] == "cand"}, key=str),
        "cpus_seen": sorted({x.get("cpu") for x in r}, key=str),
        "cand_unfound_runs": sum(1 for x in r if x["side"] == "cand"
                                 and not x["found"]),
        "max_wall_s": max(x["wall_s"] for x in r),
        "claims": len(c["candidate"]) + len(c["reference"]),
        "claims_accepted": all(x["ours"] is True and x["theirs"] is True
                               for x in c["candidate"])
        and all(x["verdict"] is True for x in c["reference"]),
        "counters_stable": all(stable.values()),
    }
    if "bands" in s:
        out["bands"] = {k: {kk: v.get(kk) for kk in ("count", "W", "N", "P")}
                        for k, v in s["bands"].items()}
    out["factors"] = {x["id"]: x["factor"] for x in cells
                      if x["status"] == "claimed"}
    return out


R = {n: row(n) for n in ("goal-strong", "goal-held-out", "guard",
                         "best-strong", "best-held-out")}
gs, gh, gd, bs, bh = (R[n] for n in R)
release = load("builds/release.json")
ident = load("identity/tree-v2-cpu4.json")["expect"]
prof = load("profile/analysis.json")
calls = load("calls/counts.json")
calls_build = load("calls/build.json")
best_wo = gm([f for cid, f in bs["factors"].items()
              if not cid.startswith("18985")])
delta = {cid: c["delta_change_rows_us"] for cid, c in prof["cells"].items()}
delta_pct = {cid: c["delta_change_rows_pct_of_node"]
             for cid, c in prof["cells"].items()}

gate1 = {"test_full": "green (rc 0)",
         "claims": sum(r["claims"] for r in R.values()),
         "claims_accepted": all(r["claims_accepted"] for r in R.values()),
         "tree_v2": f'{ident["matched"]}/{ident["total"]}',
         "max_wall_s": max(r["max_wall_s"] for r in R.values())}
gate1["pass"] = (gate1["claims_accepted"]
                 and ident["matched"] == ident["total"] == 48)
gate2 = {"tree_v2": f'{ident["matched"]}/{ident["total"]}',
         "counters_stable": {n: R[n]["counters_stable"]
                             for n in ("goal-strong", "goal-held-out",
                                       "guard")}}
gate2["pass"] = (ident["matched"] == ident["total"] == 48
                 and all(gate2["counters_stable"].values()))
gate3 = {"host": load("env.json")["host"],
         "pin": load("env.json")["pins"]["single_thread"],
         "cpus_seen": {n: R[n]["cpus_seen"] for n in R},
         "threads_seen": {n: R[n]["cand_threads_seen"] for n in R}}
gate3["pass"] = (gate3["host"] == "0aa5dec9aa8f"
                 and all(R[n]["cpus_seen"] == ["4"]
                         for n in ("goal-strong", "goal-held-out", "guard"))
                 and bs["cpus_seen"] == ["0-7"]
                 and bh["cpus_seen"] == ["0-7"])
gate4 = {"release_warnings": release["mismatch_warnings"],
         "release_profile": "pgo/aarch64.profdata",
         "release_profile_sha256": release.get("profile_sha256"),
         "calls_warnings": calls_build["pgo_mismatch_warnings"],
         "calls_profile": (calls_build.get("pgo") or {}).get("sha256"),
         "calls_counters": {cid: c["counters_identical"]
                            for cid, c in calls["cells"].items()}}
gate4["pass"] = (release["mismatch_warnings"] == 0
                 and calls_build["pgo_mismatch_warnings"] == 0
                 and gate4["release_profile_sha256"] == gate4["calls_profile"]
                 and all(gate4["calls_counters"].values()))
gate5 = {"a_a": "not run: no candidate (step 2 named no >=2% lever)"}
gate5["pass"] = None
gate6 = {"verdict": "V2 negative",
         "candidate": "none: step 2 named no >=2% lever",
         "change_rows_delta_us": delta,
         "change_rows_delta_pct_of_node": delta_pct,
         "bar_pct_of_node": 2.0,
         "calls_per_node": {cid: c["calls_per_node"]
                            for cid, c in prof["cells"].items()},
         "rows_per_call": {cid: c["rows_per_call"]
                           for cid, c in prof["cells"].items()}}
gate6["pass"] = False
gate7 = {"headline": gs["geomean"],
         "headline_found": f'{gs["cand_found_cells"]} vs {gs["ref_found_cells"]}',
         "headline_coverage": gs["coverage"],
         "long": gs["bands"]["long"], "short": gs["bands"]["short"],
         "held_out": gh["geomean"],
         "held_out_delta": round(gh["geomean"] - gs["geomean"], 4),
         "guard": gd["geomean"], "guard_target": 1.05,
         "goal_score": bs["geomean"],
         "goal_score_coverage": bs["coverage"],
         "goal_score_held_out": bh["geomean"],
         "goal_score_held_out_coverage": bh["coverage"],
         "goal_score_without_18985": best_wo,
         "goal_18985_factor": next((f for cid, f in bs["factors"].items()
                                    if cid.startswith("18985")), None),
         "goal_found": f'{bs["cand_found_cells"]} vs {bs["ref_found_cells"]}',
         "goal_held_out_found": f'{bh["cand_found_cells"]} vs {bh["ref_found_cells"]}',
         "release_same": release["same_binary"],
         "release_warnings": release["mismatch_warnings"]}
gate7["pass"] = (gate7["release_same"] and gate7["release_warnings"] == 0
                 and gs["cand_found_cells"] >= gs["ref_found_cells"]
                 and gh["cand_found_cells"] >= gh["ref_found_cells"]
                 and bs["cand_found_cells"] >= bs["ref_found_cells"]
                 and bh["cand_found_cells"] >= bh["ref_found_cells"])
res = {"rows": R, "gate1": gate1, "gate2": gate2, "gate3": gate3,
       "gate4": gate4, "gate5": gate5, "gate6": gate6, "gate7": gate7}
(m / "gates.json").write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps({k: v for k, v in res.items() if k != "rows"}, indent=2))
