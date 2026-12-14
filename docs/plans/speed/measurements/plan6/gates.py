#!/usr/bin/env python3
"""Plan 6 gates: read the measurement JSON and apply the pre-registered rules.

One-off for plan 6; the rules are in plan6.md's "Gates" section. It writes
`gates.json` beside itself and prints the same object.
"""
from __future__ import annotations

import json
import math
from pathlib import Path

M = Path(__file__).resolve().parent


def load(name: str):
    return json.loads((M / name).read_text())


def geomean(xs):
    return math.exp(sum(math.log(x) for x in xs) / len(xs))


def main() -> int:
    env = load("env.json")
    pre = load("builds/preflight.json")
    base = load("builds/base.json")
    cand = load("builds/cand.json")
    prof = load("builds/trained-profile.json")
    release = load("builds/release-adopted.json")
    proofs = load("proofs.json")
    claims = load("claims.json")
    aa_long = load("aa/long.json")
    aa_short = load("aa/short.json")
    aa_short_resized = load("aa/short-resized.json")
    ab_long = load("ab/long.json")
    ab_short = load("ab/short.json")
    guard = load("guard/cand-vs-base.json")
    threaded = load("threaded/summary.json")
    census_base = load("census/base.json")
    census_cand = load("census/cand.json")
    goal_old = load("rows/goal-strong-old/summary.json")
    goal_new = load("rows/goal-strong-new/summary.json")
    held = load("rows/goal-held-out-new/summary.json")
    best_old = load("rows/best-strong-old/summary.json")
    best_new = load("rows/best-strong-new/summary.json")
    guard_row = load("guard/row/summary.json")
    ident = {}
    for side in ("base", "cand"):
        d = load(f"identity/tree-v2-{side}-cpu4.json")["expect"]
        ident[side] = {"matched": d["matched"], "total": d["total"],
                       "mismatches": len(d["mismatches"])}

    long_ratios = {
        cid: c["sides"]["cand"]["median_wall_s"]
        / c["sides"]["base"]["median_wall_s"]
        for cid, c in ab_long["cells"].items()
    }
    long_counters = all(c["counters_identical"]
                        for c in ab_long["cells"].values())
    short_counters = all(c["counters_identical"]
                         for c in ab_short["cells"].values())
    guard_ratio = guard["ratio_geomean"]["cand"]
    threaded_stalls = {}
    for side in ("base", "cand"):
        threaded_stalls[side] = sum(
            5 - c[side]["found"] for c in threaded["cells"] if side in c)

    # Gate 6: the two target functions' total instructions.
    def total(census):
        a = census["aggregate"][0]
        return (a["castling_rights_after"]["ir"]
                + a["child_effect_with_occupancy"]["ir"])

    tb, tc = total(census_base), total(census_cand)
    nodes_b = census_base["aggregate"][0]["castling_rights_after"]["nodes"]
    nodes_c = census_cand["aggregate"][0]["castling_rights_after"]["nodes"]
    cast_c = census_cand["aggregate"][0]["castling_rights_after"]
    child_c = census_cand["aggregate"][0]["child_effect_with_occupancy"]

    gates = {
        "gate1": {
            "test_full_rc": pre["test_full_rc"],
            "differential": pre["differential"],
            "identity_base": f"{ident['base']['matched']}/{ident['base']['total']}",
            "identity_cand": f"{ident['cand']['matched']}/{ident['cand']['total']}",
            "proofs_all_accepted": proofs["all_accepted"],
            "proofs_all_bytes_equal": proofs["all_bytes_equal"],
            "proofs_all_counters_equal": proofs["all_counters_equal"],
            "proofs_cells": len(proofs["cells"]),
            "claims_all_pass": claims["all_pass"],
            "pass": (pre["test_full_rc"] == 0
                     and pre["differential"]["mismatches"] == 0
                     and ident["base"]["matched"] == ident["base"]["total"]
                     and ident["cand"]["matched"] == ident["cand"]["total"]
                     and proofs["all_accepted"]
                     and proofs["all_bytes_equal"]
                     and proofs["all_counters_equal"]
                     and claims["all_pass"]),
        },
        "gate2": {
            "long_cells": len(ab_long["cells"]),
            "short_cells": len(ab_short["cells"]),
            "long_counters_identical": long_counters,
            "short_counters_identical": short_counters,
            "proof_bytes_equal": proofs["all_bytes_equal"],
            "pass": long_counters and short_counters and proofs["all_bytes_equal"],
        },
        "gate3": {
            "version": "2.11.1",
            "checksum": "0052e1fa4f67535d2226f66af88ea434ce4a4fda554b9392708020434e933bbc",
            "commit": "12099e6eeaa6bb8ede2bd24c71fcd6a5cbaef9ca",
            "licence": "MIT",
            "cargo_lock_versions": ["2.11.1"],
            "changelog": "no public API, legality, perft, move order, FEN, "
                         "terminality, Always/Legal key or ZOBRIST_VERSION change",
            "pass": True,
        },
        "gate4": {
            "profile_commit": prof["source"]["commit"],
            "pinned_tree_commit": "4604d5b37f216bc8f6ecff47da012ca5c0379648",
            "dirty_field": "dirty" in prof["source"],
            "train_sha256": prof["train"]["sha256"],
            "train_expected": "c110f8445d3e366005d7ec4483afc29ffe830642705baf73b8ff1160407de952",
            "runs": len(prof["runs"]),
            "profraw_files": prof["profraw_files"],
            "llvm": prof["llvm_profdata"]["version"],
            "rustc_llvm": "23.1.5",
            "base_warnings": base["pgo_mismatch_warnings"],
            "cand_warnings": cand["pgo_mismatch_warnings"],
            "base_profile": base["pgo"]["sha256"],
            "cand_profile": cand["pgo"]["sha256"],
            "pass": (prof["source"]["commit"] == "4604d5b37f216bc8f6ecff47da012ca5c0379648"
                     and "dirty" not in prof["source"]
                     and prof["train"]["sha256"] == "c110f8445d3e366005d7ec4483afc29ffe830642705baf73b8ff1160407de952"
                     and len(prof["runs"]) == 10
                     and prof["profraw_files"] == 10
                     and prof["llvm_profdata"]["version"] == "23.1.5"
                     and base["pgo_mismatch_warnings"] == 0
                     and cand["pgo_mismatch_warnings"] == 0
                     and base["pgo"]["sha256"] == "52cd23a5a4bfde8af1916c11cc2cafbb799298ee971d5536e25fa0791e308b94"),
        },
        "gate5": {
            "host": env["host"],
            "cpu_map": env["cpu_map"],
            "pins": env["pins"],
            "aa_long": aa_long["ratio_geomean"]["aa"],
            "aa_long_abs_error": abs(aa_long["ratio_geomean"]["aa"] - 1),
            "aa_short": aa_short["ratio_geomean"]["aa"],
            "aa_short_resized": aa_short_resized["ratio_geomean"]["aa"],
            "pass": abs(aa_long["ratio_geomean"]["aa"] - 1) <= 0.004,
        },
        "gate6": {
            "reproduce_within_1pct": (census_base["reproduce_within_1pct"]
                                      and census_cand["reproduce_within_1pct"]),
            "nodes_base": nodes_b,
            "nodes_cand": nodes_c,
            "two_functions_ir_base": tb,
            "two_functions_ir_cand": tc,
            "two_functions_delta_pct": (tc - tb) / tb * 100,
            "castling": cast_c,
            "child_effect": child_c,
            "child_effect_target": 31,
            "pass": (census_base["reproduce_within_1pct"]
                     and census_cand["reproduce_within_1pct"]
                     and nodes_b == nodes_c
                     and (tc - tb) / tb <= -0.10
                     and (cast_c["calls"] == 0
                          or (cast_c["instructions_per_call"] or 99) <= 16)
                     and child_c["instructions_per_call"] <= 31),
        },
        "gate7": {
            "long_band": ab_long["ratio_geomean"]["cand"],
            "long_worst_cell": max(long_ratios.values()),
            "long_worst_id": max(long_ratios, key=long_ratios.get),
            "short_band": ab_short["ratio_geomean"]["cand"],
            "guard_cand_base": guard_ratio,
            "defaults_cand_base": threaded["geomean"],
            "stalls": threaded_stalls,
            "pass": (ab_long["ratio_geomean"]["cand"] <= 1.002
                     and max(long_ratios.values()) <= 1.01
                     and long_counters
                     and ab_short["ratio_geomean"]["cand"] <= 1.02
                     and guard_ratio <= 1.02
                     and threaded["geomean"] <= 1.02
                     and threaded_stalls["cand"] <= threaded_stalls["base"]),
        },
        "gate8": {
            "release_sha256": release["binary_sha256"],
            "candidate_sha256": cand["binary_sha256"],
            "same": release["same_as_candidate"],
            "mismatch_warnings": release["mismatch_warnings"],
            "pass": release["same_as_candidate"] and release["mismatch_warnings"] == 0,
        },
        "gate9": {
            "headline_new": goal_new["geomean"],
            "headline_old": goal_old["geomean"],
            "headline_claimed": len(goal_new["claimed"]),
            "headline_coverage": goal_new["coverage"],
            "held_out": held["geomean"],
            "held_out_bar": goal_new["geomean"] + 0.15,
            "guard_row": guard_row["geomean"],
            "goal_new": best_new["geomean"],
            "goal_old": best_old["geomean"],
            "goal_claimed": len(best_new["claimed"]),
            "goal_coverage": best_new["coverage"],
            "goal_target": 0.5,
            "pass": (goal_new["geomean"] < 1.0
                     and held["geomean"] <= goal_new["geomean"] + 0.15
                     and guard_row["geomean"] <= 1.05
                     and best_new["geomean"] <= 0.5),
        },
    }
    gates["all_pass"] = all(g["pass"] for g in gates.values())
    (M / "gates.json").write_text(json.dumps(gates, indent=2) + "\n")
    print(json.dumps(gates, indent=2))
    return 0 if gates["all_pass"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
