#!/usr/bin/env python3
"""`core` readings of `guided` plan 11: time per node and `instructions:u`.

`core` is not in `goal-v1`, so its time per node (gate 6) comes from here:
three interleaved repeats of provari (`m1t`, plan 9's command), the base and
the candidate, plain. Then `perf stat -e instructions:u,cycles:u,task-clock`
on the base and the candidate, three interleaved runs each (steps 2 and 5).
One process at a time. Writes `core.json` beside itself.

Evidence helper, not a row.
"""

import json
import os
import subprocess
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ORACLE = Path("/tmp/470M1-oracle")
TABLEBASES = ORACLE / "tablebases/3-4-5"
BINARIES = {"ref": ORACLE / "provari/target/release/provari",
            "base": Path("/tmp/470M1-plan11/base/470MI"),
            "cand": Path("/tmp/470M1-plan11/cand/470MI")}
FEN = "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1"
REPEATS = 3


def command(side):
    if side == "ref":
        return [str(BINARIES[side]), "prove", FEN, "--seconds", "10", "--memory",
                "192", "--guide", "model", "--seed", "0", "--json",
                "--tablebases", str(TABLEBASES)]
    return [str(BINARIES[side]), "prove", FEN, "--seconds", "10", "--memory",
            "192", "--json"]


def last_json(text):
    for line in reversed(text.splitlines()):
        if line.strip().startswith("{"):
            return json.loads(line)
    return {}


def execute(argv):
    with tempfile.TemporaryFile("w+") as out, tempfile.TemporaryFile("w+") as err:
        started = time.perf_counter()
        proc = subprocess.Popen(argv, stdout=out, stderr=err)
        _, status, _ = os.wait4(proc.pid, 0)
        wall = time.perf_counter() - started
        out.seek(0)
        payload = last_json(out.read())
    return {"wall_s": round(wall, 4), "exit": os.waitstatus_to_exitcode(status),
            "found": payload.get("found"), "mate": payload.get("mate"),
            "nodes": payload.get("nodes"), "child_evals": payload.get("child_evals"),
            "ms": payload.get("ms")}


def median(values):
    values = sorted(values)
    return values[len(values) // 2]


def main():
    time_rows, stat_rows = [], []
    for repeat in range(1, REPEATS + 1):
        for side in ("ref", "base", "cand"):
            row = execute(command(side))
            row.update({"side": side, "repeat": repeat})
            print(f"time r{repeat} {side}: {row['wall_s']} s nodes {row['nodes']}", flush=True)
            time_rows.append(row)
    for repeat in range(1, REPEATS + 1):
        for side in ("base", "cand"):
            with tempfile.NamedTemporaryFile("r", suffix=".csv") as csv:
                row = execute(["perf", "stat", "-x", ",", "-o", csv.name, "-e",
                               "instructions:u,cycles:u,task-clock", "--"] + command(side))
                row["counters"] = {
                    parts[2]: float(parts[0])
                    for parts in (line.split(",") for line in Path(csv.name).read_text().splitlines())
                    if len(parts) > 2 and parts[0] and parts[0][0].isdigit()
                }
            row.update({"side": side, "repeat": repeat})
            print(f"stat r{repeat} {side}: {row['counters'].get('instructions:u')}", flush=True)
            stat_rows.append(row)
    summary = {}
    for side in ("ref", "base", "cand"):
        rows = [r for r in time_rows if r["side"] == side]
        wall = median([r["wall_s"] for r in rows])
        summary[side] = {"median_wall_s": wall, "nodes": rows[0]["nodes"],
                         "mate": rows[0]["mate"],
                         "us_per_node": round(wall / rows[0]["nodes"] * 1e6, 3)}
    for side in ("base", "cand"):
        rows = [r for r in stat_rows if r["side"] == side]
        summary[side]["instructions_u_median"] = median(
            [r["counters"]["instructions:u"] for r in rows])
    for side in ("base", "cand"):
        summary[side]["time_per_node_vs_ref"] = round(
            summary[side]["us_per_node"] / summary["ref"]["us_per_node"], 3)
    summary["cand_over_base_instructions"] = round(
        summary["cand"]["instructions_u_median"] / summary["base"]["instructions_u_median"], 4)
    (HERE / "core.json").write_text(json.dumps(
        {"commands": {s: command(s) for s in BINARIES}, "repeats": REPEATS,
         "summary": summary, "time": time_rows, "stat": stat_rows}, indent=1) + "\n")
    print(json.dumps(summary, indent=1))


if __name__ == "__main__":
    main()
