"""Node census of a booked row: who carries the node excess.

From ROW_DIR/summary.json take every cell with factor >= --threshold and
record the node ratio, our length against the reference's same-session
mate, nodes per proof move, and each `.pvr`'s first attacker move
(`470MI line`; null when a proof is missing or fails). Class: *longer* if
our length exceeds the reference mate, *wider* if equal; *other_line* tags
differing first moves. The class with more log node excess names the next
plan; removing a class's excess holds time per node and sets its node
ratio to 1 (`factor / node_ratio`), geomean over the row's claimed cells.

Blind spots: reads one booked row; factor and mate come from the row, not
a fresh run; a missing proof hides `other_line`.
"""

from __future__ import annotations

import argparse
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import runs  # noqa: E402
from run_bench import sha256  # noqa: E402


def first_move(binary, proof: Path):
    if not proof.is_file():
        return None
    try:
        return runs.line(binary, proof).get("move")
    except RuntimeError:
        return None


def geomean(values):
    return math.exp(sum(math.log(v) for v in values) / len(values))


def census(row: Path, binary, threshold: float) -> dict:
    summary = json.loads((row / "summary.json").read_text())
    cells = []
    for cell in summary["cells"]:
        factor = cell.get("factor")
        if factor is None or factor < threshold:
            continue
        cid = cell["id"]
        ours = first_move(binary, row / "proofs" / "candidate" / f"{cid}.pvr")
        theirs = first_move(binary, row / "proofs" / "reference" / f"{cid}.pvr")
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
            "other_line": None if ours is None or theirs is None
            else ours != theirs,
            "our_first_move": ours,
            "ref_first_move": theirs,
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

    return {
        "row_dir": str(row),
        "binary_sha256": sha256(Path(binary)),
        "row_geomean": summary["geomean"],
        "claimed": len(factors),
        "threshold": threshold,
        "cells": cells,
        "log_node_excess": log_excess,
        "geomean_with_class_excess_removed": removed,
        "class_with_more_excess": max(log_excess, key=log_excess.get),
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("row_dir")
    parser.add_argument("--bin", required=True)
    parser.add_argument("--threshold", type=float, default=1.15)
    parser.add_argument("--out")
    args = parser.parse_args(argv)
    out = census(Path(args.row_dir), args.bin, args.threshold)
    if args.out:
        Path(args.out).write_text(json.dumps(out, indent=2) + "\n")
    print(json.dumps({k: v for k, v in out.items() if k != "cells"},
                     indent=2))
    for cell in out["cells"]:
        print(cell["id"], cell["class"], "factor %.4f nodes %.4f len %d/%d "
              "first %s/%s other_line %s"
              % (cell["factor"], cell["node_ratio"], cell["our_length"],
                 cell["ref_mate"], cell["our_first_move"],
                 cell["ref_first_move"], cell["other_line"]))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
