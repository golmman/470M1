#!/usr/bin/env python3
"""Plan 17 table-sweep diagnostic: a temporary build with the table forced to
144, 160 and 176 MB (memo off) against the 128 MB split, on the four wall
cells (model, `--memo 0`) and the three guard cells (`--guide hand`).

One 10 s run per cell and size. The question is not speed but whether the
tree moves: a changed `mate`, `nodes` or `child_evals` at a larger table would
break the hand guard's identity clause. The builds are diagnostics and are
never booked. Writes `table_sweep.json`.
"""

import json
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORK = Path("/tmp/470M1-plan17")
GUARD = Path("/workspace/470M1/bench/sets/guard.json")
SIZES = {"128": WORK / "baseline/target/release/470MI",
         "144": WORK / "table-144/target/release/470MI",
         "160": WORK / "table-160/target/release/470MI",
         "176": WORK / "table-176/target/release/470MI"}
FIELDS = ("found", "mate", "nodes", "child_evals", "expansions")


def last_json(text: str) -> dict:
    for line in reversed(text.splitlines()):
        line = line.strip()
        if line.startswith("{"):
            return json.loads(line)
    raise RuntimeError("no JSON line")


def run(binary: Path, fen: str, guide: str) -> dict:
    command = [str(binary), "prove", fen, "--seconds", "10", "--memory",
               "192", "--json"]
    if guide == "hand":
        command += ["--guide", "hand"]
    else:
        command += ["--memo", "0"]
    output = subprocess.run(command, capture_output=True, text=True, check=False)
    result = last_json(output.stdout)
    return {"wall": result["ms"] / 1000,
            **{key: result.get(key) for key in FIELDS}}


def main() -> None:
    model = {c["id"]: c["fen"]
             for c in json.loads((HERE / "cells-four.json").read_text())["cells"]}
    guard = {c["id"]: c["fen"]
             for c in json.loads(GUARD.read_text())["cells"]}
    sweep = {}
    for size, binary in SIZES.items():
        sweep[size] = {"model": {}, "hand": {}}
        for cid, fen in model.items():
            sweep[size]["model"][cid] = run(binary, fen, "model")
        for cid, fen in guard.items():
            sweep[size]["hand"][cid] = run(binary, fen, "hand")
        print(size, json.dumps(sweep[size]), flush=True)
    (HERE / "table_sweep.json").write_text(json.dumps(sweep, indent=2) + "\n")


if __name__ == "__main__":
    main()
