#!/usr/bin/env python3
"""Node census (plan19 gate 8): no new runs.

From the booked `goal-v1` strong row, take every cell with factor >= 1.15 and
record the node ratio, our length against provari's same-session mate, nodes
per proof move, and the first attacker move of each `.pvr` (`470MI line`).

Class: *longer* if our length exceeds provari's mate, *wider* if the lengths
are equal; *other line* is a tag when the first moves differ. The class that
carries more of the log node excess names the next L4 plan. The factor with
that class's excess removed holds time per node and sets its node ratio to 1:
`factor / node_ratio` on that class's cells, the geomean over the row's 20.
"""
import json
import math
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
BIN = Path("/tmp/470M1-plan19/bin/base")
ROW = HERE / "goal-strong"


def line(proof: Path) -> dict:
    done = subprocess.run([str(BIN), "line", str(proof)], capture_output=True,
                          text=True, check=False)
    rows = [row for row in done.stdout.splitlines() if row.startswith("{")]
    return json.loads(rows[-1]) if rows else {}


def geomean(values):
    return math.exp(sum(math.log(v) for v in values) / len(values))


summary = json.loads((ROW / "summary.json").read_text())
cells = []
for cell in summary["cells"]:
    factor = cell.get("factor")
    if factor is None or factor < 1.15:
        continue
    cid = cell["id"]
    ours = line(ROW / "proofs" / "candidate" / f"{cid}.pvr")
    theirs = line(ROW / "proofs" / "reference" / f"{cid}.pvr")
    our_length = cell["cand"]["mate"]
    ref_mate = cell["ref"]["mate"]
    node_ratio = cell["cand"]["nodes"] / cell["ref"]["nodes"]
    kind = "longer" if our_length > ref_mate else "wider"
    cells.append({
        "id": cid,
        "factor": factor,
        "node_ratio": node_ratio,
        "our_length": our_length,
        "ref_mate": ref_mate,
        "class": kind,
        "other_line": ours.get("move") != theirs.get("move"),
        "our_first_move": ours.get("move"),
        "ref_first_move": theirs.get("move"),
        "our_nodes": cell["cand"]["nodes"],
        "ref_nodes": cell["ref"]["nodes"],
        "our_nodes_per_move": cell["cand"]["nodes"] / our_length,
        "ref_nodes_per_move": cell["ref"]["nodes"] / ref_mate,
        "our_wall_s": cell["cand"]["median_wall_s"],
        "ref_wall_s": cell["ref"]["median_wall_s"],
    })

log_excess = {"longer": 0.0, "wider": 0.0}
for cell in cells:
    log_excess[cell["class"]] += math.log(cell["node_ratio"])

factors = {cell["id"]: cell["factor"] for cell in summary["cells"]
           if cell.get("factor") is not None}
removed = {}
for kind in ("longer", "wider", "both"):
    adjusted = dict(factors)
    for cell in cells:
        if kind == "both" or cell["class"] == kind:
            adjusted[cell["id"]] = cell["factor"] / cell["node_ratio"]
    removed[kind] = geomean(list(adjusted.values()))

winner = max(log_excess, key=log_excess.get)
out = {
    "row_geomean": summary["geomean"],
    "claimed": len(factors),
    "threshold": 1.15,
    "cells": cells,
    "log_node_excess": log_excess,
    "geomean_with_class_excess_removed": removed,
    "class_with_more_excess": winner,
}
(HERE / "census.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps({k: v for k, v in out.items() if k != "cells"}, indent=2))
for cell in cells:
    print(cell["id"], cell["class"], "factor %.4f nodes %.4f len %d/%d "
          "first %s/%s other_line %s nodes/move %d/%d"
          % (cell["factor"], cell["node_ratio"], cell["our_length"],
             cell["ref_mate"], cell["our_first_move"], cell["ref_first_move"],
             cell["other_line"], cell["our_nodes_per_move"],
             cell["ref_nodes_per_move"]))
