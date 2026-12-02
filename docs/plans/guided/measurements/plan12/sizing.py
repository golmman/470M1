#!/usr/bin/env python3
"""Size the levers left after plan 12's per-node split. Arithmetic only.

Reads `attribution.json` and plan 11's `analysis.json`, writes `sizing.json`.
No product code, no run, no row. Every figure here is a what-if built from a
measured share and a stated assumption; the report says so.
"""

import json
import math
import statistics
from pathlib import Path

HERE = Path(__file__).resolve().parent
PLAN11 = HERE.parent / "plan11" / "analysis.json"
GUIDE = ["guide: first layer", "guide: transform", "guide: dense stacks"]
SIX = ["dfc0cc9f9cf8", "b9a7ed7eb368", "dd3f89766a40", "61e7a0c5244b",
       "889610a7f3d7", "c2bf494a61e0"]
HEADLINE = 1.0664
TIME_PER_NODE = 1.0509


def main():
    attribution = json.loads((HERE / "attribution.json").read_text())
    p11 = json.loads(PLAN11.read_text())
    cells = attribution["cells"]
    names = list(cells)

    # (a) Per-node parity: with time per node at 1.0, the factor is the
    # 19-cell node ratio. It comes from plan 11's claimed rows.
    claimed = [c for c in p11["strong"]["cells"]
               if c.get("cand_status") == "claimed"]
    ratios = {c["id"]: c["cand_nodes"] / c["ref_nodes"] for c in claimed}
    node_ratio = math.exp(sum(math.log(v) for v in ratios.values()) / len(ratios))

    # (b) L1 memo: the position-pure guide work (first layer, transform,
    # dense stacks) repeated on the r = 1.30-1.51 expansions of a distinct
    # position. The model's two dots are not separable from feature
    # extraction in the self-time profile, so they stay out.
    pure = {c: sum(cells[c]["sides"]["cand"]["us_per_node_by_category"][k]
                   for k in GUIDE) for c in names}
    pure_mean = statistics.mean(pure.values())
    ref_mean = statistics.mean(
        cells[c]["sides"]["ref"]["us_per_node"] for c in names)
    # The headline's time per node (1.0509) is the 19-cell geomean; the
    # four cells here are its measured sample. A gain in µs/node is scaled
    # by the mean reference µs/node to a ratio change.
    gain = {r: pure_mean * (1 - 1 / r) for r in (1.30, 1.51)}
    factor_delta = {r: g / ref_mean * node_ratio for r, g in gain.items()}
    # Placement cost: a hash and a value per distinct position, or the whole
    # `Transformed` (1024 values + 512 chunk bytes + counts, ~1.55 KB).
    expansions = {"18985b7b1ff9": 1035372, "1afa6ba696a7": 1551904,
                  "db6a741c723f": 374151, "core": 177479}
    placement = {}
    for cell, n in expansions.items():
        distinct = [n / 1.30, n / 1.51]
        placement[cell] = {
            "expansions": n,
            "distinct_positions": [round(d) for d in distinct],
            "memo_12_b_mb": [round(d * 12 / 1e6, 2) for d in distinct],
            "transformed_1552_b_mb": [round(d * 1552 / 1e6, 1)
                                      for d in distinct],
        }

    # (c) Nodes: the six cells whose factor is above 1.2 (plan 11's report).
    # Their log contribution to the 19-cell node ratio, and the ratio if
    # their excess over 1.0 were removed.
    logs = sum(math.log(v) for v in ratios.values())
    six_logs = sum(math.log(ratios[k]) for k in SIX)
    without = math.exp((logs - six_logs) / len(ratios))
    factor_without = HEADLINE * without / node_ratio

    # What if only the read positive levers were closed, everything else
    # (including our faster legality and allocator) unchanged? This is not
    # "per-node parity": that is (a), where every category matches.
    four_cell_ratio = math.exp(sum(
        math.log(cells[c]["time_per_node_ratio"]) for c in names) / len(names))
    model_delta = statistics.mean(
        cells[c]["delta_by_category"]["guide: model step"] for c in names)
    numbers_delta = statistics.mean(
        cells[c]["delta_by_category"]["numbers/iteration"] for c in names)

    def closed(delta):
        ratio = four_cell_ratio - delta / ref_mean
        return {"four_cell_time_per_node_ratio": round(ratio, 4),
                "factor": round(ratio * node_ratio, 4)}

    out = {
        "session": "guided plan 12", "status": "sizing only; no row",
        "basis": {
            "headline_factor": HEADLINE,
            "headline_time_per_node": TIME_PER_NODE,
            "node_ratio_19_cells": round(node_ratio, 4),
            "ref_us_per_node_4_cells": round(ref_mean, 4),
            "our_us_per_node_4_cells": {
                c: cells[c]["sides"]["cand"]["us_per_node"] for c in names},
        },
        "(a)_per_node_parity": {
            "factor": round(node_ratio, 4),
            "reaches_below_one": node_ratio < 1.0,
            "reading": "time per node at 1.0 leaves the 19-cell node ratio; "
                       "it is above 1.0, so per-node work alone cannot beat "
                       "provari on this ruler",
            "cheapest_decisive_experiment": "none needed: this is plan 11's "
                                            "claimed tree, re-read",
            "read_levers_closed": {
                "note": "not per-node parity: only the read positive "
                        "categories move, our faster legality and allocator "
                        "stay",
                "model_step_only": closed(model_delta),
                "model_step_and_numbers": closed(model_delta + numbers_delta),
            },
        },
        "(b)_l1_memo": {
            "pure_categories": GUIDE,
            "model_dots_separable": False,
            "pure_us_per_node_by_cell": {c: round(v, 4) for c, v in pure.items()},
            "pure_us_per_node_mean": round(pure_mean, 4),
            "pure_share_of_our_time": round(
                pure_mean / statistics.mean(
                    cells[c]["sides"]["cand"]["us_per_node"] for c in names), 4),
            "r_range": [1.30, 1.51],
            "gain_us_per_node": {str(r): round(g, 4) for r, g in gain.items()},
            "factor_delta": {str(r): round(d, 4) for r, d in factor_delta.items()},
            "headline_after": {
                "r_1.30": round(HEADLINE - factor_delta[1.30], 4),
                "r_1.51": round(HEADLINE - factor_delta[1.51], 4)},
            "placement_cost": placement,
            "cheapest_decisive_experiment": "memo only `output_for`'s value "
                                            "for the `core` cell and time it; "
                                            "one cell, one build",
        },
        "(c)_nodes": {
            "six_cells": SIX,
            "node_ratios": {k: round(ratios[k], 4) for k in SIX},
            "log_share_of_net_node_ratio": round(six_logs / logs, 2),
            "node_ratio_without_excess": round(without, 4),
            "factor_without_excess": round(factor_without, 4),
            "reading": "the six carry more than the whole net node ratio; the "
                       "other 13 are net negative. Removing their excess "
                       "alone would take the 19-cell factor to about 1.00",
            "cheapest_decisive_experiment": "count our extra nodes per proof "
                                            "move on one cell against provari's "
                                            "tree; no build",
        },
        "note": "Each lever is a what-if from a measured share and a stated "
                "assumption, not a row. The per-node split is this session's; "
                "the 19-cell tree and factor are plan 11's.",
    }
    (HERE / "sizing.json").write_text(json.dumps(out, indent=1) + "\n")
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
