#!/usr/bin/env python3
"""Sizing arithmetic for plan19's report: no new runs.

(a) The booked row's geomean, from `goal-strong/summary.json`.
(b) The node-excess what-ifs, from `census.json`: each cell's factor divided
    by its node ratio, time per node held.
(c) The table set-up lever: a fixed cut from every candidate wall, sized by
    `fixed_cost.json`'s `--evals 1` pair, where the tree is held at the root
    and only the memory plan changes: the product split costs 4.5-5.4 ms more
    than `--memory 1` on `e026` and `4445`.
"""
import json
import math
import statistics
from pathlib import Path

HERE = Path(__file__).resolve().parent


def geomean(values):
    return math.exp(sum(math.log(v) for v in values) / len(values))


summary = json.loads((HERE / "goal-strong" / "summary.json").read_text())
cells = [c for c in summary["cells"] if c.get("factor") is not None]
census = json.loads((HERE / "census.json").read_text())
fixed = json.loads((HERE / "fixed_cost.json").read_text())

row = geomean([c["factor"] for c in cells])
allocation = fixed["allocation_cost"]
table_cut = statistics.mean(v["allocation_cost_s"] for v in allocation.values())
whatif = {}
for cut_ms in (3.0, table_cut * 1000):
    factors = [(c["cand"]["median_wall_s"] - cut_ms / 1000)
               / c["ref"]["median_wall_s"] for c in cells]
    whatif[f"{cut_ms:.1f}ms"] = geomean(factors)

out = {
    "row_geomean": row,
    "node_excess_removed": census["geomean_with_class_excess_removed"],
    "allocation_cost_ms": {cid: v["allocation_cost_s"] * 1000
                           for cid, v in allocation.items()},
    "table_setup_cut_ms": table_cut * 1000,
    "table_whatif": whatif,
}
(HERE / "sizing.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps(out, indent=2))
