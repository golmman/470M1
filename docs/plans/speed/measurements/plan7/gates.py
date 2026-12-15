#!/usr/bin/env python3
"""Plan 7 gates: read the probe and preflight evidence and record the stop.

V5 stopped at gate 3 (hit rate below 0.60 on the probe cells), so the
candidate, profile, A/A, A/B and rows were not built or measured. The rebased
baseline rows are diagnostics only.
"""
from __future__ import annotations

import json
import math
from pathlib import Path

M = Path(__file__).resolve().parent


def load(name):
    return json.loads((M / name).read_text())


def geomean(xs):
    return math.exp(sum(math.log(x) for x in xs) / len(xs))


def claims_ok(path):
    d = load(path)
    rows = d.get("reference", []) + d.get("candidate", [])
    if not rows:
        return False
    for r in rows:
        if "ours" in r:
            if not (r.get("ours") and r.get("theirs")):
                return False
        elif "verdict" in r:
            if not r.get("verdict"):
                return False
    return True


def main():
    env = load("env.json")
    pre = load("builds/preflight.json")
    ident = load("identity/tree-v2-release-cpu4.json")["expect"]
    census = load("probe/census.json")
    split = load("probe/profile/split.json")
    cells = ("dfc0cc9f9cf8", "1051b3d28a27", "db6a741c723f")
    # Chosen candidate layout: 16-byte header, 12 bytes/move, cap 32;
    # direct-mapped slots rounded down to a power of two.
    layout = census["entry_layout"]
    chosen_cap = 32
    size_results = {}
    for cid in cells:
        sims = census["cells"][cid]["simulations"]
        match = [s for s in sims
                 if s["cap"] == chosen_cap and s["slots"]]
        best = max(match, key=lambda s: s["reexp_hit_rate"])
        size_results[cid] = {
            "expansions": census["cells"][cid]["expansions"],
            "reexpansions": census["cells"][cid]["reexpansions"],
            "reexpansion_share": census["cells"][cid]["reexpansion_share"],
            "max_scored_moves": census["cells"][cid]["max_scored_moves"],
            "median_scored_moves": census["cells"][cid]["median_scored_moves"],
            "best_size_mb": best["mb"],
            "slot_bytes": best["slot_bytes"],
            "slots": best["slots"],
            "reexp_hit_rate": best["reexp_hit_rate"],
            "overall_hit_rate": best["overall_hit_rate"],
            "all_sizes": [
                {"mb": s["mb"], "slots": s["slots"],
                 "reexp_hit_rate": s["reexp_hit_rate"],
                 "overall_hit_rate": s["overall_hit_rate"]}
                for s in match],
        }
    reexp_ok = all(size_results[c]["reexpansion_share"] > 0.20 for c in cells)
    hit_ok = all(size_results[c]["reexp_hit_rate"] >= 0.60 for c in cells)
    pure_share_ub = min(split["cells"][c]["pure_module_share"] for c in cells)
    overall_ub = max(size_results[c]["overall_hit_rate"] for c in cells)
    gross_ub = pure_share_ub * overall_ub
    rebased = {}
    for name in ("goal-strong-old", "guard-old", "best-strong-old"):
        d = load(f"rebased/{name}/summary.json")
        rebased[name] = {
            "geomean": d["geomean"],
            "coverage": d["coverage"],
            "claimed": len(d["claimed"]),
            "unstable": d.get("unstable", []),
            "censored": d.get("censored", []),
            "claims_ok": claims_ok(f"rebased/{name}/claims.json"),
        }
    gates = {
        "preflight": {
            "test_full_rc": pre["test_full_rc"],
            "differential_mismatches": pre["differential"]["mismatches"],
            "release_sha256": pre["release_sha256"],
            "expected_digest": pre["expected_digest"],
            "identity": f"{ident['matched']}/{ident['total']}",
            "pass": (pre["test_full_rc"] == 0
                     and pre["differential"]["mismatches"] == 0
                     and pre["release_sha256"] == pre["expected_digest"]
                     and ident["matched"] == ident["total"]),
        },
        "gate3_probe": {
            "cells": size_results,
            "reexpansion_above_20pct": reexp_ok,
            "histogram_recorded": all(len(census["cells"][c]["histogram"]) == 40
                                      for c in cells),
            "move_counts_recorded": all("scored_move_counts" in census["cells"][c]
                                        for c in cells),
            "entry_layout": layout,
            "chosen_cap": chosen_cap,
            "slot_bytes": layout["header_bytes"] + layout["move_bytes"] * chosen_cap,
            "hit_at_least_60pct_all_cells": hit_ok,
            "pure_module_share_upper_bound_min": pure_share_ub,
            "overall_hit_rate_upper_bound_max": overall_ub,
            "gross_upper_bound": gross_ub,
            "gross_bar": 0.02,
            "pass": reexp_ok and hit_ok and gross_ub >= 0.02,
        },
        "gate6_keep": {"status": "not run: gate 3 missed, V5 negative"},
        "gates_4_5_7_8": {"status": "not run: probe stop"},
        "rebased_diagnostics": rebased,
        "host_rebaseline": {
            "plan6_host": "0aa5dec9aa8f",
            "this_host": env["host"],
            "note": "PD19 host re-read: baseline binary 4a5d7e5b on this host, no candidate row",
        },
    }
    gates["all_pass"] = gates["preflight"]["pass"] and gates["gate3_probe"]["pass"]
    gates["verdict"] = "V5 negative (gate 3: hit rate below 0.60; candidate not kept)"
    (M / "gates.json").write_text(json.dumps(gates, indent=2) + "\n")
    print(json.dumps(gates, indent=2))
    return 0 if gates["verdict"].startswith("V5 negative") else 1


if __name__ == "__main__":
    raise SystemExit(main())
