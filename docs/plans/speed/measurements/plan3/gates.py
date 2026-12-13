#!/usr/bin/env python3
"""speed plan3 gates from the booked readings; no new runs.

Gate 1 correctness, 2 same search, 3 probe, 4 profile, 5 A/A, 6 keep (V4
negative), 7 rows (none: negative; the guard diagnostic is recorded).
"""
import json
import math
import statistics
import sys
from pathlib import Path

m = Path(sys.argv[1])
load = lambda p: json.loads((m / p).read_text())
gm = lambda xs: round(math.exp(sum(map(math.log, xs)) / len(xs)), 6) if xs else None
LONG = ["1051b3d28a27", "18985b7b1ff9", "1afa6ba696a7", "61e7a0c5244b",
        "69b38a99ef0a", "889610a7f3d7", "8ac94bdaadd9", "b9a7ed7eb368",
        "c2bf494a61e0", "db6a741c723f", "dd3f89766a40", "dfc0cc9f9cf8"]
SHORT = ["4445f150cfad", "4610032faa96", "ae8763570b09", "c5809c3fdba1"]


def ab(name):
    p = load(name)
    ratios = {cid: c["sides"][next(s for s in c["sides"] if s != "base")]
              ["ratio_to_first"] for cid, c in p["cells"].items()}
    counters = all(c["counters_identical"] for c in p["cells"].values())
    spreads = {cid: max(c["sides"][s]["spread"] for s in c["sides"])
               for cid, c in p["cells"].items()}
    side = next(s for s in next(iter(p["cells"].values()))["sides"]
                if s != "base")
    return {"ratio_geomean": p["ratio_geomean"][side],
            "ratios": ratios, "counters_identical": counters,
            "max_spread": max(spreads.values()), "spreads": spreads}


def band(name, ids):
    p = load(name)
    ratios = [p["cells"][cid]["sides"][next(
        s for s in p["cells"][cid]["sides"] if s != "base")]["ratio_to_first"]
        for cid in ids]
    return gm(ratios)


def symbol_us(cell, side, needle, exclude=None):
    runs = [r for r in PROFILE["runs"] if r["cell"] == cell and r["side"] == side]
    vals = []
    for r in runs:
        for key, cost in r["functions"].items():
            if needle in key and (exclude is None or exclude not in key):
                vals.append(cost / r["nodes"] / 1000)
                break
    return statistics.median(vals) if vals else None


def node_us(cell, side):
    runs = [r for r in PROFILE["runs"] if r["cell"] == cell and r["side"] == side]
    return statistics.median(r["ms"] / r["nodes"] * 1e3 for r in runs)


PROFILE = load("profile/record.json")
release = load("builds/release.json")
probe = load("builds/probe.json")
cand = load("builds/candidate.json")
cand_old = load("builds/candidate-oldpgo.json")
head_new = load("builds/head-newpgo.json")
probe_ab = load("builds/probe-ab.json")
ident_base = load("identity/tree-v2-cpu4.json")["expect"]
ident_cand = load("identity/candidate-tree-v2-cpu4.json")["expect"]
calls = load("calls/counts.json")
calls_build = load("calls/build.json")
proofs = load("proofs.json")
aa_long = ab("aa/long.json")
aa_short = ab("aa/short.json")
aa_short_resized = ab("aa/short-resized.json")
v4_long = ab("ab/v4-long.json")
v4_short = ab("ab/v4-short.json")
cand_long = ab("ab/cand-long.json")
cand_short = ab("ab/cand-short.json")
head_long = ab("ab/headpgo-long.json")
head_short = ab("ab/headpgo-short.json")
guard = load("guard-check.json")

probe_cells = {}
for cid in ("dfc0cc9f9cf8", "1051b3d28a27"):
    combine = symbol_us(cid, "cand", "numbers::combine")
    mid = symbol_us(cid, "cand", ">::mid", exclude="combine")
    ref_mid = symbol_us(cid, "ref", "Dfpn>::mid")
    nodes = node_us(cid, "cand")
    probe_cells[cid] = {
        "combine_us": combine, "mid_us": mid, "ref_mid_us": ref_mid,
        "node_us": nodes,
        "combine_share": combine / nodes if combine and nodes else None,
        "gap_us": (combine + mid - ref_mid)
        if None not in (combine, mid, ref_mid) else None,
    }
combine_share = min(v["combine_share"] for v in probe_cells.values())
gap_mean = statistics.mean(v["gap_us"] for v in probe_cells.values())

gate1 = {
    "test_full": "green (rc 0)",
    "tree_v2": f'{ident_base["matched"]}/{ident_base["total"]}',
    "candidate_tree_v2": f'{ident_cand["matched"]}/{ident_cand["total"]}',
    "proofs": {cid: {"bytes_equal": c["bytes_equal"],
                     "accepted": c["accepted"],
                     "counters_equal": c["counters_equal"]}
               for cid, c in proofs["cells"].items()},
}
gate1["pass"] = (ident_base["matched"] == ident_base["total"] == 48
                 and ident_cand["matched"] == ident_cand["total"] == 48
                 and all(c["bytes_equal"] and c["accepted"]
                         for c in proofs["cells"].values()))
gate2 = {
    "tree_v2": f'{ident_cand["matched"]}/{ident_cand["total"]}',
    "v4_counters": v4_long["counters_identical"] and v4_short["counters_identical"],
    "cand_counters": cand_long["counters_identical"] and cand_short["counters_identical"],
}
gate2["pass"] = (ident_cand["matched"] == ident_cand["total"] == 48
                 and gate2["v4_counters"] and gate2["cand_counters"])
gate3 = {"cells": probe_cells, "bar_share": 0.02, "bar_gap_us": 0.01,
         "combine_share_min": combine_share, "gap_mean_us": gap_mean,
         "blind_spot": "provari's combine is inlined into its mid; the gap is "
                       "our combine+mid minus provari's mid, an upper bound on "
                       "the combine gap"}
gate3["pass"] = combine_share >= 0.02 and gap_mean >= 0.01
gate4 = {
    "release_warnings": release["mismatch_warnings"],
    "probe_warnings": probe["mismatch_warnings"],
    "candidate_warnings": cand["pgo_mismatch_warnings"],
    "candidate_profile": cand["pgo"]["sha256"],
    "head_new_warnings": head_new["pgo_mismatch_warnings"],
    "head_new_profile": head_new["pgo"]["sha256"],
    "calls_warnings": calls_build["pgo_mismatch_warnings"],
    "calls_profile": calls_build["pgo"]["sha256"],
    "probe_wall": probe_ab["ratio_geomean"]["probe"],
    "probe_counters": all(c["counters_identical"]
                          for c in probe_ab["cells"].values()),
}
gate4["pass"] = (all(gate4[k] == 0 for k in
                     ("release_warnings", "probe_warnings",
                      "candidate_warnings", "head_new_warnings",
                      "calls_warnings"))
                 and abs(gate4["probe_wall"] - 1) <= 0.01
                 and gate4["probe_counters"])
gate5 = {
    "long": {"geomean": aa_long["ratio_geomean"],
             "max_abs_delta": max(abs(r - 1) for r in aa_long["ratios"].values()),
             "max_spread": aa_long["max_spread"], "bar": 0.004},
    "short_5": {"geomean": aa_short["ratio_geomean"],
                "max_abs_delta": max(abs(r - 1) for r in aa_short["ratios"].values()),
                "max_spread": aa_short["max_spread"], "bar": 0.02},
    "short_20_resize": {"geomean": aa_short_resized["ratio_geomean"],
                        "max_abs_delta": max(abs(r - 1) for r in aa_short_resized["ratios"].values()),
                        "max_spread": aa_short_resized["max_spread"], "bar": 0.02},
    "unstable_short": sum(1 for s in aa_short_resized["spreads"].values() if s >= 0.20),
    "note": "long passes; the four short cells are below the instrument's "
            "resolution on this host (spreads 15-72%) and carry no factor",
}
gate5["pass_long"] = gate5["long"]["max_abs_delta"] <= 0.004
gate5["pass_short"] = gate5["short_20_resize"]["max_abs_delta"] <= 0.02
gate5["pass"] = gate5["pass_long"] and gate5["pass_short"]
gate6 = {
    "v4_alone_long": v4_long["ratio_geomean"],
    "v4_alone_cells_worse_than_1": sum(1 for r in v4_long["ratios"].values() if r > 1),
    "v4_alone_cells": len(v4_long["ratios"]),
    "retrain_alone_long": head_long["ratio_geomean"],
    "candidate_long": cand_long["ratio_geomean"],
    "keep_bar": 0.98,
    "verdict": "V4 negative: the layout alone is 1.005; the candidate's 0.909 "
               "is the stale-profile retrain, which HEAD alone reproduces at 0.908",
}
gate6["pass"] = v4_long["ratio_geomean"] <= 0.98
gate7 = {
    "row": None,
    "reason": "V4 negative: no ledger row",
    "guard": guard["ratio_geomean"]["cand"],
    "guard_target": 1.05,
    "guard_cells": {cid: c["sides"]["cand"]["ratio_to_first"]
                    for cid, c in guard["cells"].items()},
}
gate7["pass"] = None
res = {"rows": {"aa_long": aa_long["ratio_geomean"],
                "aa_short_5": aa_short["ratio_geomean"],
                "aa_short_20": aa_short_resized["ratio_geomean"],
                "v4_long": v4_long["ratio_geomean"],
                "v4_short": v4_short["ratio_geomean"],
                "cand_long": cand_long["ratio_geomean"],
                "cand_short": cand_short["ratio_geomean"],
                "head_new_long": head_long["ratio_geomean"],
                "head_new_short": head_short["ratio_geomean"]},
       "calls": {cid: {k: c["calls"][k] for k in
                       ("combine_calls_per_node", "children_per_expansion",
                        "children_per_combine")}
                 for cid, c in calls["cells"].items()},
       "gate1": gate1, "gate2": gate2, "gate3": gate3, "gate4": gate4,
       "gate5": gate5, "gate6": gate6, "gate7": gate7}
(m / "gates.json").write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps({k: v for k, v in res.items() if k != "rows"}, indent=2))
