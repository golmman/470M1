#!/usr/bin/env python3
"""Instruction and cycle counts for plan 16's keep rule.

Three interleaved repeats per cell, baseline against candidate, pinned to
Firestorm CPU 4. `perf stat` reads `instructions:u` and `cycles:u` from the
Apple PMU over the completing 10 s search, where the memo is active (10 s
needs 15 MB of proofs, leaving a surplus; 60 s needs it all and turns the
memo off) and both sides do identical work. `callgrind` gives exact `Ir` at
a deterministic `--seconds 10 --evals 200000`, short enough to run. Writes
`instructions.json`.
"""

import json
import math
import re
import statistics
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
PLAIN = Path("/tmp/470M1-plan16/plain/target/release/470MI")
CAND = Path("/tmp/470M1-plan16/candidate/target/release/470MI")
FEN = {c["id"]: c["fen"]
       for c in json.loads((HERE / "cells-four.json").read_text())["cells"]}
PERF = re.compile(r"^\s*([\d,]+)\s+apple_firestorm_pmu/(instructions|cycles)/u")


def last_json(text: str) -> dict:
    for line in reversed(text.splitlines()):
        if line.strip().startswith("{"):
            return json.loads(line)
    raise RuntimeError("no JSON line")


def perf(binary: Path, fen: str) -> tuple[int, int, dict]:
    command = ["taskset", "-c", "4", "perf", "stat",
               "-e", "instructions:u,cycles:u", "--", str(binary), "prove",
               fen, "--seconds", "10", "--json"]
    done = subprocess.run(command, capture_output=True, text=True, check=True)
    counts = {}
    for line in done.stderr.splitlines():
        found = PERF.match(line)
        if found:
            counts[found.group(2)] = int(found.group(1).replace(",", ""))
    return counts["instructions"], counts["cycles"], last_json(done.stdout)


def callgrind(binary: Path, fen: str) -> tuple[int, dict]:
    with tempfile.TemporaryDirectory() as tmp:
        out = Path(tmp) / "callgrind.out"
        command = ["taskset", "-c", "4", "valgrind", "--tool=callgrind",
                   f"--callgrind-out-file={out}", "--quiet", str(binary),
                   "prove", fen, "--seconds", "10", "--evals", "200000",
                   "--json"]
        done = subprocess.run(command, capture_output=True, text=True, check=True)
        for line in out.read_text().splitlines():
            if line.startswith("summary:"):
                return int(line.split()[1]), last_json(done.stdout)
        raise RuntimeError(f"no callgrind summary in {out}")


def main() -> None:
    cells = {}
    for cid, fen in FEN.items():
        readings = {side: {"instructions": [], "cycles": [], "nodes": []}
                    for side in ("plain", "candidate")}
        for _ in range(3):
            for side, binary in (("plain", PLAIN), ("candidate", CAND)):
                instructions, cycles, result = perf(binary, fen)
                readings[side]["instructions"].append(instructions)
                readings[side]["cycles"].append(cycles)
                readings[side]["nodes"].append(result["nodes"])
        callgrind_ir = {}
        for side, binary in (("plain", PLAIN), ("candidate", CAND)):
            ir, result = callgrind(binary, fen)
            callgrind_ir[side] = {"ir": ir, "nodes": result["nodes"]}
        medians = {side: {key: statistics.median(readings[side][key])
                          for key in ("instructions", "cycles", "nodes")}
                   for side in readings}
        cell = {"perf": readings, "median": medians, "callgrind": callgrind_ir}
        for key in ("instructions", "cycles"):
            cell[f"{key}_ratio"] = (medians["candidate"][key]
                                    / medians["plain"][key])
        cell["ir_ratio"] = (callgrind_ir["candidate"]["ir"]
                            / callgrind_ir["plain"]["ir"])
        cells[cid] = cell
        print(cid, f"instructions {cell['instructions_ratio']:.6f}",
              f"cycles {cell['cycles_ratio']:.6f}",
              f"Ir {cell['ir_ratio']:.6f}", flush=True)
    ratios = {key: [cell[f"{key}_ratio"] for cell in cells.values()]
              for key in ("instructions", "cycles", "ir")}
    result = {
        "command": "taskset -c 4 perf stat -e instructions:u,cycles:u -- "
                   "BIN prove FEN --seconds 10 --evals 200000 --json",
        "callgrind": "taskset -c 4 valgrind --tool=callgrind ... same command",
        "cells": cells,
        "geomean": {key: math.exp(sum(math.log(v) for v in values)
                                  / len(values))
                    for key, values in ratios.items()},
        "all_fall": {key: all(v < 1.0 for v in values)
                     for key, values in ratios.items()},
    }
    (HERE / "instructions.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"geomean": result["geomean"],
                      "all_fall": result["all_fall"]}, indent=2))


if __name__ == "__main__":
    main()
