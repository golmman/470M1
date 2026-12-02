#!/usr/bin/env python3
"""Timing and cycles/instructions profiles for `guided` plan 12.

Evidence helper for `G8`: split the remaining extra time per node against
provari. It runs plan 10's four fixed cells with plan 9's command shapes, one
process at a time, the two sides interleaved, and writes `<mode>.json` beside
itself. `profile` also writes `profiles/<cell>-<side>-r<k>.json` (one file per
repeat) and `profiles/<cell>-<side>.json` (their sum); the `perf.data` files
stay under `--work`.

Modes:
  time     plain binaries, wall/nodes/mate (the walls of the attribution)
  debug    the line-tables builds, one run each (gate 2)
  profile  the line-tables builds under
           `perf record -e cycles:u,instructions:u -F 4000`
  parse    re-read existing `perf.data` files after a parser fix; no new runs

Cycles give the time split and instructions the work split, so every
category also gets an IPC. The pair works on this AMD host; the fallback in
the plan (two passes, cycles first) was not needed.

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
WORK = Path("/tmp/470M1-plan12")
ORACLE = Path("/tmp/470M1-oracle")
TABLEBASES = ORACLE / "tablebases/3-4-5"
BINARIES = {
    "plain": {"ref": ORACLE / "provari/target/release/provari",
              "cand": WORK / "plain/target/release/470MI"},
    "debug": {"ref": WORK / "provari-target/release/provari",
              "cand": WORK / "debug/target/release/470MI"},
}
FREQUENCY = 4000
EVENTS = ("cycles:u", "instructions:u")

# Plan 11's candidate/reference rows on these four cells: the tree is the
# gate, the time per node is gate 3. `core` is not in `goal-v1`; its row is
# plan 11's `core.json`.
CELLS = {
    "18985b7b1ff9": {
        "set": "goal-v1",
        "fen": "rnbqk1nr/p2pp2p/2p3p1/1p2Pp2/3P4/2NB4/PPP2PPP/R1BQK2R w KQkq - 0 1",
        "plan11": {"ref": {"nodes": 1232246, "mate": 23},
                   "cand": {"nodes": 1295847, "mate": 28},
                   "time_per_node": 1.1003},
    },
    "1afa6ba696a7": {
        "set": "goal-v1",
        "fen": "rnbqkb1r/pppp2pp/5n2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
        "plan11": {"ref": {"nodes": 2644237, "mate": 37},
                   "cand": {"nodes": 2395622, "mate": 37},
                   "time_per_node": 1.0964},
    },
    "db6a741c723f": {
        "set": "goal-v1",
        "fen": "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
        "plan11": {"ref": {"nodes": 550440, "mate": 19},
                   "cand": {"nodes": 610730, "mate": 20},
                   "time_per_node": 1.0351},
    },
    "core": {
        "set": "best-v1",
        "fen": "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
        "plan11": {"ref": {"nodes": 325545, "mate": 15},
                   "cand": {"nodes": 304690, "mate": 15},
                   "time_per_node": 1.0480},
    },
}
SIDES = ("ref", "cand")

# `perf script -F event,period,ip,sym,dso` prints period, event, ip, symbol,
# then the dso in parentheses. Symbols may contain spaces.
ROW = re.compile(r"^\s*(\d+)\s+(\S+):\s+([0-9a-f]+)\s+(.*?)\s+\((.*)\)\s*$")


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
    """Per-(event, dso, symbol) period and samples of one `perf.data`."""
    script = subprocess.run(
        ["perf", "script", "-i", str(data), "-F", "event,period,ip,sym,dso"],
        capture_output=True, text=True, check=True).stdout
    rows = {event: {} for event in EVENTS}
    for line in script.splitlines():
        match = ROW.match(line)
        if not match:
            continue
        period, event, _ip, symbol, dso = match.groups()
        if event not in rows:
            continue
        key = f"{dso}\t{symbol}"
        old = rows[event].get(key, (0, 0))
        rows[event][key] = (old[0] + int(period), old[1] + 1)
    return rows


def write_table(path, cell, side, repeat, rows):
    symbols = []
    keys = set().union(*(rows[e] for e in EVENTS))
    for key in keys:
        dso, symbol = key.split("\t", 1)
        entry = {"dso": dso, "symbol": symbol}
        for event in EVENTS:
            period, samples = rows[event].get(key, (0, 0))
            entry[event] = {"period": period, "samples": samples}
        symbols.append(entry)
    symbols.sort(key=lambda r: -r["cycles:u"]["period"])
    path.write_text(json.dumps({
        "cell": cell, "side": side, "repeat": repeat,
        "event": f"{','.join(EVENTS)} -F {FREQUENCY} (user space, "
                 f"perf_event_paranoid 2)",
        "report": "perf script -F event,period,ip,sym,dso, aggregated by "
                  "(dso, symbol); period is the event count of the samples",
        "cycles": sum(r["cycles:u"]["period"] for r in symbols),
        "instructions": sum(r["instructions:u"]["period"] for r in symbols),
        "samples": sum(r["cycles:u"]["samples"] for r in symbols),
        "samples_instructions": sum(r["instructions:u"]["samples"] for r in symbols),
        "symbols": symbols,
    }, indent=1) + "\n")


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
                    prefix = ["perf", "record", "-q", "-e", ",".join(EVENTS),
                              "-F", str(FREQUENCY), "-o", str(data), "--"]
                row = execute(prefix + argv)
                row.update({"id": cell, "side": side, "repeat": repeat,
                            "binary": kind, "command": argv})
                if mode == "profile":
                    table = perf_table(data)
                    row["cycles"] = sum(p for p, _ in table["cycles:u"].values())
                    row["instructions"] = sum(
                        p for p, _ in table["instructions:u"].values())
                    row["samples"] = sum(s for _, s in table["cycles:u"].values())
                    row["samples_instructions"] = sum(
                        s for _, s in table["instructions:u"].values())
                    write_table(
                        HERE / "profiles" / f"{cell}-{side}-r{repeat}.json",
                        cell, side, repeat, table)
                    agg = tables.setdefault((cell, side), {e: {} for e in EVENTS})
                    for event in EVENTS:
                        for key, (period, samples) in table[event].items():
                            old = agg[event].get(key, (0, 0))
                            agg[event][key] = (old[0] + period, old[1] + samples)
                print(f"{mode} r{repeat} {cell} {side}: {row['wall_s']} s, "
                      f"nodes {row['nodes']}, mate {row['mate']}"
                      + (f", {row['samples']} cycles samples" if "samples" in row else ""),
                      flush=True)
                rows.append(row)
    for (cell, side), agg in tables.items():
        write_table(HERE / "profiles" / f"{cell}-{side}.json", cell, side,
                    0, agg)
    return rows


def reparse(work):
    """Re-read existing `perf.data` files after a parser fix; no new runs."""
    path = HERE / "profile.json"
    data = json.loads(path.read_text())
    tables = {}
    for row in data["rows"]:
        data_file = work / "perf" / f"{row['id']}-{row['side']}-{row['repeat']}.data"
        table = perf_table(data_file)
        row["cycles"] = sum(p for p, _ in table["cycles:u"].values())
        row["instructions"] = sum(p for p, _ in table["instructions:u"].values())
        row["samples"] = sum(s for _, s in table["cycles:u"].values())
        row["samples_instructions"] = sum(
            s for _, s in table["instructions:u"].values())
        write_table(HERE / "profiles" / f"{row['id']}-{row['side']}-r{row['repeat']}.json",
                    row["id"], row["side"], row["repeat"], table)
        agg = tables.setdefault((row["id"], row["side"]),
                                {e: {} for e in EVENTS})
        for event in EVENTS:
            for key, (period, samples) in table[event].items():
                old = agg[event].get(key, (0, 0))
                agg[event][key] = (old[0] + period, old[1] + samples)
        print(f"parse r{row['repeat']} {row['id']} {row['side']}: "
              f"{row['samples']} cycles samples", flush=True)
    for (cell, side), agg in tables.items():
        write_table(HERE / "profiles" / f"{cell}-{side}.json", cell, side, 0, agg)
    path.write_text(json.dumps(data, indent=1) + "\n")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=["time", "debug", "profile", "parse"])
    parser.add_argument("--repeats", type=int)
    parser.add_argument("--cells", default=",".join(CELLS))
    parser.add_argument("--work", default=str(WORK))
    args = parser.parse_args()
    if args.mode == "parse":
        reparse(Path(args.work))
        return
    repeats = args.repeats or {"time": 3, "debug": 1, "profile": 3}[args.mode]
    cells = args.cells.split(",")
    started = datetime.now(timezone.utc).isoformat()
    rows = run_mode(args.mode, cells, repeats, Path(args.work))
    kind = "debug" if args.mode in ("debug", "profile") else "plain"
    (HERE / f"{args.mode}.json").write_text(json.dumps({
        "mode": args.mode, "started": started, "repeats": repeats,
        "order": "repeat-major; per cell, reference then candidate; one "
                 "process at a time",
        "binaries": {side: str(path) for side, path in BINARIES[kind].items()},
        "events": list(EVENTS), "frequency": FREQUENCY,
        "cells": {c: CELLS[c] for c in cells},
        "rows": rows,
    }, indent=1) + "\n")


if __name__ == "__main__":
    main()
