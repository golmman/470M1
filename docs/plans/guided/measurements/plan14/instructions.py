#!/usr/bin/env python3
"""Instruction counts for plan 14's keep rule, with callgrind.

`perf stat -e instructions:u` reports "no supported events" on this aarch64
container, so `callgrind`'s exact `Ir` is the substitute. Three interleaved
repeats on the four wall cells, `--memo 0` against `--memo 32`, at a
deterministic `--seconds 60 --evals 200000`. Writes `instructions.json`.
"""

import json
import statistics
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
CAND = Path("/tmp/470M1-plan14/candidate/target/release/470MI")
FEN = {c["id"]: c["fen"]
       for c in json.loads((HERE / "cells-four.json").read_text())["cells"]}


def summary(path: Path) -> int:
    for line in path.read_text().splitlines():
        if line.startswith("summary:"):
            return int(line.split()[1])
    raise RuntimeError(f"no callgrind summary in {path}")


def run(fen: str, memo: int, tag: str) -> tuple[int, dict]:
    with tempfile.TemporaryDirectory() as tmp:
        out = Path(tmp) / "callgrind.out"
        command = ["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}",
                   "--quiet", str(CAND), "prove", fen, "--seconds", "60",
                   "--evals", "200000", "--memo", str(memo), "--json"]
        done = subprocess.run(command, capture_output=True, text=True, check=True)
        result = json.loads([line for line in done.stdout.splitlines()
                             if line.strip().startswith("{")][-1])
        return summary(out), result


def main() -> None:
    cells = {}
    for cid, fen in FEN.items():
        repeats = {"0": [], "32": [], "0_nodes": [], "32_nodes": []}
        for index in range(3):
            for memo in (0, 32):
                ir, result = run(fen, memo, f"{cid}-{memo}-{index}")
                repeats[str(memo)].append(ir)
                repeats[f"{memo}_nodes"].append(result["nodes"])
        cells[cid] = {
            "ir": {key: repeats[key] for key in ("0", "32")},
            "nodes": {key: repeats[key] for key in ("0_nodes", "32_nodes")},
            "median_ir": {key: statistics.median(repeats[key])
                          for key in ("0", "32")},
        }
        median = cells[cid]["median_ir"]
        cells[cid]["ratio"] = median["32"] / median["0"]
        print(cid, median, f"{cells[cid]['ratio']:.6f}", flush=True)
    ratios = [cell["ratio"] for cell in cells.values()]
    result = {
        "host_note": "perf stat -e instructions:u reports 'no supported "
                     "events' on this aarch64 container; callgrind Ir is exact",
        "command": "valgrind --tool=callgrind ... prove FEN --seconds 60 "
                   "--evals 200000 --memo {0,32} --json",
        "cells": cells,
        "geomean_ratio": (lambda values: __import__("math").exp(
            sum(__import__("math").log(v) for v in values) / len(values)))(ratios),
        "all_fall": all(cell["ratio"] < 1.0 for cell in cells.values()),
    }
    (HERE / "instructions.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"all_fall": result["all_fall"],
                      "geomean_ratio": result["geomean_ratio"]}, indent=2))


if __name__ == "__main__":
    main()
