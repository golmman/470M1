#!/usr/bin/env python3
"""Timing, debug-build check, profiles and counters for `guided` plan 10.

Evidence helper for `G8`: where the per-node time goes against provari. It
runs plan 10's four fixed cells with plan 9's command shapes, one process at
a time, the two sides interleaved, and writes `<mode>.json` beside itself.
`profile` also writes `profiles/<cell>-<side>.json`, the per-symbol table
aggregated over the repeats; the `perf.data` files stay under `--work`.

Modes:
  time     plain binaries, wall/nodes/mate (the walls of the attribution)
  debug    the line-tables builds, one run each (gate 2)
  profile  the line-tables builds under `perf record -e cpu-clock -F 4000`
  stat     plain binaries under `perf stat` (diagnostic, not gated)

This is a diagnostic: it books no row. The bench driver remains the
authority for rows.
"""

import argparse
import json
import os
import re
import subprocess
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORK = Path("/tmp/470M1-plan10")
ORACLE = Path("/tmp/470M1-oracle")
TABLEBASES = ORACLE / "tablebases/3-4-5"
BINARIES = {
    "plain": {"ref": ORACLE / "provari/target/release/provari",
              "cand": WORK / "plain/470MI"},
    "debug": {"ref": WORK / "provari-debug/provari",
              "cand": WORK / "debug/470MI"},
}
FREQUENCY = 4000

# Plan 9's single-thread row (`goal-strong`) and, for `core`, its
# multi-thread row (`best-strong`): same reference and candidate commands.
CELLS = {
    "18985b7b1ff9": {
        "set": "goal-v1",
        "fen": "rnbqk1nr/p2pp2p/2p3p1/1p2Pp2/3P4/2NB4/PPP2PPP/R1BQK2R w KQkq - 0 1",
        "plan9": {"ref": {"wall_s": 1.92, "nodes": 1232246, "mate": 23},
                  "cand": {"wall_s": 3.80, "nodes": 1295847, "mate": 28},
                  "time_per_node": 1.886},
    },
    "1afa6ba696a7": {
        "set": "goal-v1",
        "fen": "rnbqkb1r/pppp2pp/5n2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
        "plan9": {"ref": {"wall_s": 4.24, "nodes": 2644237, "mate": 37},
                  "cand": {"wall_s": 6.62, "nodes": 2395622, "mate": 37},
                  "time_per_node": 1.722},
    },
    "db6a741c723f": {
        "set": "goal-v1",
        "fen": "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
        "plan9": {"ref": {"wall_s": 0.88, "nodes": 550440, "mate": 19},
                  "cand": {"wall_s": 1.59, "nodes": 610730, "mate": 20},
                  "time_per_node": 1.630},
    },
    "core": {
        "set": "best-v1",
        "fen": "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
        "plan9": {"ref": {"wall_s": 0.55, "nodes": 325545, "mate": 15},
                  "cand": {"wall_s": 0.84, "nodes": 304690, "mate": 15},
                  "time_per_node": 1.649},
    },
}
SIDES = ("ref", "cand")

# `perf report --stdio -F period,sample,dso,sym`: period, samples, dso,
# `[.]`/`[k]`, symbol (which may contain spaces).
ROW = re.compile(r"^\s*(\d+)\s+(\d+)\s+(\S+)\s+\[(.)\]\s+(.*?)\s*$")


def command(side, binary, fen):
    if side == "ref":
        return [str(binary), "prove", fen, "--seconds", "10", "--memory",
                "192", "--guide", "model", "--seed", "0", "--json",
                "--tablebases", str(TABLEBASES)]
    return [str(binary), "prove", fen, "--seconds", "10", "--memory", "192",
            "--json"]


def last_json(text):
    for line in reversed(text.splitlines()):
        line = line.strip()
        if line.startswith("{"):
            return json.loads(line)
    return {}


def execute(argv):
    """Run one process; wall, rusage and the program's JSON result."""
    with tempfile.TemporaryFile("w+") as out, tempfile.TemporaryFile("w+") as err:
        started = time.perf_counter()
        proc = subprocess.Popen(argv, stdout=out, stderr=err)
        _, status, usage = os.wait4(proc.pid, 0)
        wall = time.perf_counter() - started
        proc.returncode = os.waitstatus_to_exitcode(status)
        out.seek(0)
        err.seek(0)
        stdout, stderr = out.read(), err.read()
    payload = last_json(stdout)
    return {
        "wall_s": round(wall, 4),
        "user_s": round(usage.ru_utime, 4),
        "sys_s": round(usage.ru_stime, 4),
        "minor_faults": usage.ru_minflt,
        "returncode": proc.returncode,
        "found": bool(payload.get("found")),
        "mate": payload.get("mate"),
        "nodes": payload.get("nodes"),
        "ms": payload.get("ms"),
        "stderr_tail": stderr[-400:] if proc.returncode else "",
    }


def perf_table(data):
    """Per-(dso, symbol) period and samples of one `perf.data`."""
    report = subprocess.run(
        ["perf", "report", "-i", str(data), "--stdio", "--no-children",
         "--sort", "dso,symbol", "-F", "period,sample,dso,sym",
         "--percent-limit", "0"],
        capture_output=True, text=True, check=True).stdout
    rows = {}
    for line in report.splitlines():
        if line.startswith("#"):
            continue
        match = ROW.match(line)
        if match:
            key = f"{match.group(3)}\t{match.group(5)}"
            period, samples = int(match.group(1)), int(match.group(2))
            old = rows.get(key, (0, 0))
            rows[key] = (old[0] + period, old[1] + samples)
    return rows


def run_mode(mode, cells, repeats, work):
    kind = "debug" if mode in ("debug", "profile") else "plain"
    rows = []
    tables = {}
    for repeat in range(1, repeats + 1):
        for cell in cells:
            for side in SIDES:
                argv = command(side, BINARIES[kind][side], CELLS[cell]["fen"])
                prefix = []
                data = None
                if mode == "profile":
                    data = work / "perf" / f"{cell}-{side}-{repeat}.data"
                    data.parent.mkdir(parents=True, exist_ok=True)
                    prefix = ["perf", "record", "-q", "-e", "cpu-clock", "-F",
                              str(FREQUENCY), "-o", str(data), "--"]
                elif mode == "stat":
                    data = work / "stat" / f"{cell}-{side}-{repeat}.csv"
                    data.parent.mkdir(parents=True, exist_ok=True)
                    prefix = ["perf", "stat", "-x", ",", "-o", str(data), "-e",
                              "cycles:u,instructions:u,task-clock", "--"]
                row = execute(prefix + argv)
                row.update({"id": cell, "side": side, "repeat": repeat,
                            "binary": kind, "command": argv})
                if mode == "profile":
                    table = perf_table(data)
                    row["period_ns"] = sum(p for p, _ in table.values())
                    row["samples"] = sum(s for _, s in table.values())
                    agg = tables.setdefault((cell, side), {})
                    for key, (period, samples) in table.items():
                        old = agg.get(key, (0, 0))
                        agg[key] = (old[0] + period, old[1] + samples)
                elif mode == "stat":
                    row["counters"] = {
                        parts[2]: float(parts[0])
                        for parts in (line.split(",") for line in
                                      data.read_text().splitlines())
                        if len(parts) > 2 and parts[0] and parts[0][0].isdigit()
                    }
                print(f"{mode} r{repeat} {cell} {side}: {row['wall_s']} s, "
                      f"nodes {row['nodes']}, mate {row['mate']}"
                      + (f", {row['samples']} samples" if "samples" in row else ""),
                      flush=True)
                rows.append(row)
    for (cell, side), agg in tables.items():
        out = HERE / "profiles" / f"{cell}-{side}.json"
        out.parent.mkdir(exist_ok=True)
        symbols = sorted(
            ({"dso": k.split("\t")[0], "symbol": k.split("\t")[1],
              "period_ns": p, "samples": s} for k, (p, s) in agg.items()),
            key=lambda r: -r["period_ns"])
        out.write_text(json.dumps({
            "cell": cell, "side": side, "repeats": repeats,
            "event": f"cpu-clock -F {FREQUENCY} (user space, perf_event_paranoid 2)",
            "report": "perf report --stdio --no-children --sort dso,symbol "
                      "-F period,sample,dso,sym --percent-limit 0, summed "
                      "over the repeats",
            "period_ns": sum(r["period_ns"] for r in symbols),
            "samples": sum(r["samples"] for r in symbols),
            "symbols": symbols,
        }, indent=1) + "\n")
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=["time", "debug", "profile", "stat"])
    parser.add_argument("--repeats", type=int)
    parser.add_argument("--cells", default=",".join(CELLS))
    parser.add_argument("--work", default=str(WORK))
    parser.add_argument("--cand-bin", help="another candidate binary (diagnostic)")
    parser.add_argument("--tag", help="writes <mode>-<tag>.json")
    args = parser.parse_args()
    if args.cand_bin:
        BINARIES["plain"]["cand"] = Path(args.cand_bin)
    repeats = args.repeats or {"time": 3, "debug": 1, "profile": 3,
                               "stat": 1}[args.mode]
    cells = args.cells.split(",")
    started = datetime.now(timezone.utc).isoformat()
    rows = run_mode(args.mode, cells, repeats, Path(args.work))
    name = f"{args.mode}-{args.tag}" if args.tag else args.mode
    (HERE / f"{name}.json").write_text(json.dumps({
        "mode": args.mode, "started": started, "repeats": repeats,
        "order": "repeat-major; per cell, reference then candidate; one "
                 "process at a time",
        "binaries": {side: str(path) for side, path in
                     BINARIES["debug" if args.mode in ("debug", "profile")
                              else "plain"].items()},
        "cells": {c: CELLS[c] for c in cells},
        "rows": rows,
    }, indent=1) + "\n")


if __name__ == "__main__":
    main()
