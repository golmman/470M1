#!/usr/bin/env python3
"""Gates 2, 5, 6 and 7 of `guided` plan 11 from the driver's outputs.

Reads `{base,cand}-{strong,held-out}/summary.json` and `claims.json`,
`guard/summary.json`, `core.json` and `tree-check.json`; writes
`analysis.json` beside itself. Evidence helper, not a row.
"""

import hashlib
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
FOUR = ("18985b7b1ff9", "1afa6ba696a7", "db6a741c723f")


def load(path):
    return json.loads((HERE / path).read_text())


def geomean(values):
    return math.exp(sum(math.log(v) for v in values) / len(values)) if values else None


def sha(path):
    path = ROOT / path
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None


def cells(summary):
    return {cell["id"]: cell for cell in summary["cells"]}


def claims(split, side):
    data = load(f"{side}-{split}/claims.json")
    return {row["id"]: row for row in data["candidate"]}, {row["id"]: row for row in data["reference"]}


def repeat_identical(split, side):
    """Per cell, whether the candidate's found repeats share one counter set
    (the driver's `counters_identical` mixes in the reference's rows)."""
    sets = {}
    for row in load(f"{side}-{split}/results.json")["rows"]:
        if row["side"] == "cand" and row["found"]:
            sets.setdefault(row["id"], set()).add(
                (row["mate"], row["nodes"], row["child_evals"], row["expansions"]))
    return {cell: len(found) == 1 for cell, found in sets.items()}


def split_reading(split):
    base, cand = load(f"base-{split}/summary.json"), load(f"cand-{split}/summary.json")
    bcells, ccells = cells(base), cells(cand)
    common = sorted(set(base["claimed"]) & set(cand["claimed"]))
    rows = []
    tree_equal = True
    bclaims, _ = claims(split, "base")
    cclaims, crefs = claims(split, "cand")
    repeats = {side: repeat_identical(split, side) for side in ("base", "cand")}
    for cell_id in sorted(ccells):
        b, c = bcells[cell_id], ccells[cell_id]
        row = {"id": cell_id, "base_status": b["status"], "cand_status": c["status"],
               "base_factor": b["factor"], "cand_factor": c["factor"],
               "ref_mate": c["ref"]["mate"], "ref_nodes": c["ref"]["nodes"],
               "cand_mate": c["cand"]["mate"], "cand_nodes": c["cand"]["nodes"],
               "cand_child_evals": c["cand"]["child_evals"],
               "cand_repeats_identical": repeats["cand"].get(cell_id),
               "base_repeats_identical": repeats["base"].get(cell_id)}
        if c["factor"] is not None:
            row["time_per_node_cand_over_ref"] = round(
                (c["cand"]["median_wall_s"] / c["cand"]["nodes"])
                / (c["ref"]["median_wall_s"] / c["ref"]["nodes"]), 4)
        if b["status"] == "claimed" and c["status"] == "claimed":
            same = all(b["cand"][k] == c["cand"][k] for k in ("nodes", "child_evals", "mate"))
            bp, cp = sha(bclaims[cell_id]["proof"]), sha(cclaims[cell_id]["proof"])
            row.update({"tree_equal": same, "pvr_equal": bp == cp and bp is not None,
                        "pvr_sha256": cp})
            tree_equal &= same and bp == cp
        cc = cclaims.get(cell_id)
        row["claim"] = {"ours": cc and cc["ours"], "provari": cc and cc["theirs"],
                        "ref_provari": crefs.get(cell_id, {}).get("verdict")}
        rows.append(row)
    cand_common = geomean([ccells[i]["factor"] for i in common])
    base_common = geomean([bcells[i]["factor"] for i in common])
    return {
        "base": {"coverage": base["coverage"], "geomean": base["geomean"], "censored": base["censored"],
                 "unstable": base["unstable"], "bounds": base["bounds"]},
        "cand": {"coverage": cand["coverage"], "geomean": cand["geomean"], "censored": cand["censored"],
                 "unstable": cand["unstable"], "bounds": cand["bounds"]},
        "ratio_cand_over_base_geomeans": round(cand["geomean"] / base["geomean"], 4),
        "common_cells": len(common),
        "common_geomean_base": round(base_common, 4),
        "common_geomean_cand": round(cand_common, 4),
        "ratio_on_common_cells": round(cand_common / base_common, 4),
        "ref_found": {"base_session": sum(1 for c in bcells.values() if c["ref"]["found"]),
                      "cand_session": sum(1 for c in ccells.values() if c["ref"]["found"])},
        "tree_equal_on_cells_claimed_by_both": tree_equal,
        "repeats_identical": all(v for side in repeats.values() for v in side.values()),
        "all_cand_claims_accepted": all(r["claim"]["ours"] is True and r["claim"]["provari"] is True
                                        for r in rows if r["cand_status"] == "claimed"),
        "cells": rows,
    }


def main():
    strong, held = split_reading("strong"), split_reading("held-out")
    guard = load("guard/summary.json")
    core = load("core.json")["summary"]
    tree = load("tree-check.json")
    per_node = {r["id"]: r.get("time_per_node_cand_over_ref") for r in strong["cells"] if r["id"] in FOUR}
    per_node["core"] = core["cand"]["time_per_node_vs_ref"]
    out = {
        "gate2": {"tree_check_all_equal": tree["all_equal"], "tree_check_all_accepted": tree["all_accepted"],
                  "rows_strong": strong["tree_equal_on_cells_claimed_by_both"],
                  "rows_held_out": held["tree_equal_on_cells_claimed_by_both"],
                  "pvr_equal_cells": sum(1 for r in strong["cells"] + held["cells"] if r.get("pvr_equal")),
                  "cells_claimed_by_both": sum(1 for r in strong["cells"] + held["cells"] if "pvr_equal" in r),
                  "repeats_identical": strong["repeats_identical"] and held["repeats_identical"]},
        "gate3": {"strong": strong["all_cand_claims_accepted"], "held_out": held["all_cand_claims_accepted"],
                  "guard": all(r["ours"] is True and r["theirs"] is True
                               for r in load("guard/claims.json")["candidate"])},
        "gate5": {"ratio": strong["ratio_cand_over_base_geomeans"],
                  "ratio_on_common_cells": strong["ratio_on_common_cells"],
                  "rule": "<= 0.65 on target; 0.65-0.95 adopt and profile; > 0.95 no adoption"},
        "gate6": {"time_per_node_cand_over_ref": per_node, "limit": 1.25,
                  "core_instructions_u": {"base": core["base"]["instructions_u_median"],
                                          "cand": core["cand"]["instructions_u_median"],
                                          "ratio": core["cand_over_base_instructions"]}},
        "gate7": {"held_out_cand_geomean": held["cand"]["geomean"], "strong_plus_0_15": round(strong["cand"]["geomean"] + 0.15, 4),
                  "held_out_coverage": held["cand"]["coverage"], "held_out_base_coverage": held["base"]["coverage"],
                  "guard_geomean": guard["geomean"], "guard_coverage": guard["coverage"]},
        "strong": strong,
        "held_out": held,
        "guard": {"coverage": guard["coverage"], "geomean": guard["geomean"],
                  "cells": [{"id": c["id"], "factor": c["factor"], "mate": c["cand"]["mate"],
                             "child_evals": c["cand"]["child_evals"], "ref_mate": c["ref"]["mate"]}
                            for c in guard["cells"]]},
    }
    (HERE / "analysis.json").write_text(json.dumps(out, indent=1) + "\n")
    print(json.dumps({k: out[k] for k in ("gate2", "gate3", "gate5", "gate6", "gate7")}, indent=1))


if __name__ == "__main__":
    main()
