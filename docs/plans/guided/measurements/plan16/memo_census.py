#!/usr/bin/env python3
"""Plan 16 census: the learned guide's memo size on the four wall cells.

`memo_ab.json` is `--memo 32` against `--memo 1`, three interleaved repeats
per cell, medians and the factor `1 / 32`. `memo_sweep.json` is one run per
size (0, 1, 2, 4, 8, 16, 32 MB) per cell, as a diagnostic. Every run is 10 s,
192 MB, seed 0, pinned to CPU 4 by the caller. Counters and the memo's own
hit/lookup counters are recorded, never compared as a factor.
"""

import json
import statistics
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
BIN = Path("/tmp/470M1-plan16/plain/target/release/470MI")
SIZES = (0, 1, 2, 4, 8, 16, 32)
FIELDS = ("found", "mate", "nodes", "child_evals", "expansions", "root")


def cells() -> dict[str, str]:
    data = json.loads((HERE / "cells-four.json").read_text())
    return {c["id"]: c["fen"] for c in data["cells"]}


def last_json(text: str) -> dict:
    for line in reversed(text.splitlines()):
        line = line.strip()
        if line.startswith("{"):
            return json.loads(line)
    raise RuntimeError("no JSON line")


def run(fen: str, memo: int) -> dict:
    command = [str(BIN), "prove", fen, "--seconds", "10", "--memory", "192",
               "--memo", str(memo), "--json"]
    output = subprocess.run(command, capture_output=True, text=True, check=False)
    return last_json(output.stdout)


def median_run(runs: list[dict]) -> dict:
    return {
        "wall": statistics.median(run["ms"] for run in runs) / 1000,
        "mate": runs[0].get("mate"),
        **{key: runs[0].get(key) for key in FIELDS},
        "memo_mb": runs[0].get("memo_mb"),
        "memo_hits": runs[0].get("memo_hits"),
        "memo_lookups": runs[0].get("memo_lookups"),
        "walls": [run["ms"] / 1000 for run in runs],
    }


def main() -> None:
    four = cells()
    ab = {}
    for cid, fen in four.items():
        a = [run(fen, 32) for _ in range(3)]
        b = [run(fen, 1) for _ in range(3)]
        ma, mb = median_run(a), median_run(b)
        ab[cid] = {
            "memo32": ma,
            "memo1": mb,
            "factor": mb["wall"] / ma["wall"],
            "tree_equal": all(ma[key] == mb[key] for key in FIELDS),
        }
    factors = [cell["factor"] for cell in ab.values()]
    ab_summary = {
        "cells": ab,
        "geomean": statistics.geometric_mean(factors),
        "all_tree_equal": all(cell["tree_equal"] for cell in ab.values()),
    }
    (HERE / "memo_ab.json").write_text(json.dumps(ab_summary, indent=2) + "\n")

    sweep = {}
    for size in SIZES:
        sweep[str(size)] = {}
        for cid, fen in four.items():
            result = run(fen, size)
            sweep[str(size)][cid] = {
                "wall": result["ms"] / 1000,
                **{key: result.get(key) for key in FIELDS},
                "memo_mb": result.get("memo_mb"),
                "memo_hits": result.get("memo_hits"),
                "memo_lookups": result.get("memo_lookups"),
            }
    (HERE / "memo_sweep.json").write_text(json.dumps(sweep, indent=2) + "\n")
    print(json.dumps({"geomean": ab_summary["geomean"],
                      "all_tree_equal": ab_summary["all_tree_equal"],
                      "sweep": {size: {cid: round(cell["wall"], 3)
                                       for cid, cell in row.items()}
                                for size, row in sweep.items()}}, indent=2))


if __name__ == "__main__":
    main()
