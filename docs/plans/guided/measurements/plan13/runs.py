#!/usr/bin/env python3
"""Timing, profiles and instruction counts for `guided` plan 13.

Evidence helper for `G8`: align the function boundaries and land two
tree-invariant clean-ups. It runs plan 12's four fixed cells with plan 9's
command shapes, one process at a time, the two sides interleaved, and writes
`<mode>.json` beside itself.

Modes:
  time     plain binaries, wall/nodes/mate on four cells (baseline)
  debug    the line-tables builds, one run each (gate 3)
  profile  the line-tables builds under
           `perf record -e cycles:u,instructions:u -F 4000`, on the two
           line-table cells; symbols and inline source files per repeat
  stat     the plain binaries under
           `perf stat -e cycles:u,instructions:u,branch-misses:u,
           L1-dcache-load-misses:u,cache-misses:u` on `core`
  arms     baseline and a candidate binary under `perf stat -e instructions:u`
           on four cells, three repeats, for the `PD14` keep rule
  wall     baseline and a candidate binary, wall/nodes, three interleaved
           repeats on four cells (gate 5, diagnostic)
  parse    re-read existing `perf.data` files; no new runs

Raw `perf.data` stays under `/tmp/470M1-plan13/perf/` and is not committed.
The bench driver remains the authority for rows.
"""

import argparse
import json
import os
import re
import subprocess
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORK = Path("/tmp/470M1-plan13")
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
STAT_EVENTS = ("cycles:u", "instructions:u", "branch-misses:u",
               "L1-dcache-load-misses:u", "cache-misses:u")

CELLS = {
    "18985b7b1ff9": {
        "set": "goal-v1",
        "fen": "rnbqk1nr/p2pp2p/2p3p1/1p2Pp2/3P4/2NB4/PPP2PPP/R1BQK2R w KQkq - 0 1",
        "plan12": {"ref": {"nodes": 1232246, "mate": 23},
                   "cand": {"nodes": 1295847, "mate": 28},
                   "time_per_node": 1.0748},
    },
    "1afa6ba696a7": {
        "set": "goal-v1",
        "fen": "rnbqkb1r/pppp2pp/5n2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
        "plan12": {"ref": {"nodes": 2644237, "mate": 37},
                   "cand": {"nodes": 2395622, "mate": 37},
                   "time_per_node": 1.0797},
    },
    "db6a741c723f": {
        "set": "goal-v1",
        "fen": "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
        "plan12": {"ref": {"nodes": 550440, "mate": 19},
                   "cand": {"nodes": 610730, "mate": 20},
                   "time_per_node": 0.9921},
    },
    "core": {
        "set": "best-v1",
        "fen": "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
        "plan12": {"ref": {"nodes": 325545, "mate": 15},
                   "cand": {"nodes": 304690, "mate": 15},
                   "time_per_node": 1.0623},
    },
}
PROFILE_CELLS = ("18985b7b1ff9", "core")
SIDES = ("ref", "cand")

ROW = re.compile(r"^\s*(\d+)\s+(\S+?):\s+([0-9a-f]+)\s+(.*?)\s+\((.*?)\)\s*$")
SPECIAL = re.compile(r"^(.*)\+(0x[0-9a-f]+)$")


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


def perf_stat(argv, events):
    prefix = ["perf", "stat", "-x,", "-e", ",".join(events), "--"]
    with tempfile.TemporaryFile("w+") as out, tempfile.TemporaryFile("w+") as err:
        started = time.perf_counter()
        proc = subprocess.Popen(prefix + argv, stdout=out, stderr=err)
        _, status, _usage = os.wait4(proc.pid, 0)
        wall = time.perf_counter() - started
        proc.returncode = os.waitstatus_to_exitcode(status)
        out.seek(0)
        err.seek(0)
        stdout, stderr = out.read(), err.read()
    payload = last_json(stdout)
    counts = {}
    for line in stderr.splitlines():
        parts = line.split(",")
        if len(parts) < 3:
            continue
        try:
            value = int(parts[0])
        except ValueError:
            continue
        event = parts[2].strip()
        if event in events:
            counts[event] = counts.get(event, 0) + value
    return {
        "wall_s": round(wall, 4),
        "returncode": proc.returncode,
        "found": bool(payload.get("found")),
        "mate": payload.get("mate"),
        "nodes": payload.get("nodes"),
        "counts": counts,
        "stderr_tail": stderr[-400:] if proc.returncode else "",
    }


def perf_rows(data):
    """(event, period, dso, offset, symbol) for every sample in `perf.data`."""
    script = subprocess.run(
        ["perf", "script", "-i", str(data), "-F",
         "event,period,ip,dsoff,sym,dso"],
        capture_output=True, text=True, check=True).stdout
    rows = []
    for line in script.splitlines():
        match = ROW.match(line)
        if not match:
            continue
        period, event, _ip, symbol, dso = match.groups()
        offset = None
        special = SPECIAL.match(dso)
        if special:
            dso, offset = special.group(1), int(special.group(2), 16)
        rows.append((event, int(period), dso, offset, symbol))
    return rows


def source_lines(binary, offsets):
    """Innermost source file for each DSO offset, from addr2line's inline chain."""
    wanted = sorted({o for o in offsets if o is not None})
    if not wanted:
        return {}
    text = "\n".join(f"0x{o:x}" for o in wanted) + "\n"
    proc = subprocess.run(
        ["addr2line", "-a", "-e", str(binary), "-f", "-C", "-i"],
        input=text, capture_output=True, text=True, check=False)
    lines = proc.stdout.splitlines()
    result = {}
    i = 0
    while i < len(lines):
        head = lines[i].strip()
        if not head.startswith("0x"):
            i += 1
            continue
        offset = int(head, 16)
        i += 1
        # The innermost frame's function, then its file:line; deeper inline
        # frames follow. The first file is the origin of the instruction.
        file = None
        if i + 1 < len(lines):
            file = lines[i + 1].strip()
        result[offset] = None if file.startswith("??") else file.split(":")[0]
        # Skip this address's frames until the next address header.
        while i < len(lines) and not lines[i].strip().startswith("0x"):
            i += 1
    return result


def add(table, event, period, key, samples=1):
    old = table.setdefault(key, {e: {"period": 0, "samples": 0} for e in EVENTS})
    old[event]["period"] += period
    old[event]["samples"] += samples


def parse_profile(data, cell, side, repeat):
    rows = perf_rows(data)
    binaries = {str(BINARIES["debug"]["cand"]), str(BINARIES["debug"]["ref"])}
    files = {}
    for dso in binaries:
        offsets = {o for _e, _p, d, o, _s in rows if d == dso and o is not None}
        files.update(source_lines(dso, offsets))
    symbols = {}
    source = {}
    samples = 0
    instructions = 0
    for event, period, dso, offset, symbol in rows:
        if event not in EVENTS:
            continue
        if event == "cycles:u":
            samples += 1
        else:
            instructions += 1
        add(symbols, event, period, f"{dso}\t{symbol}")
        file = files.get(offset) if dso in binaries else None
        add(source, event, period, f"{Path(dso).name}\t{file or '[unknown]'}\t{symbol}")
    return {
        "cell": cell, "side": side, "repeat": repeat,
        "event": f"{','.join(EVENTS)} -F {FREQUENCY} (user space, "
                 f"perf_event_paranoid {open('/proc/sys/kernel/perf_event_paranoid').read().strip()})",
        "report": "perf script -F event,period,ip,dsoff,sym,dso, aggregated by "
                  "(dso, symbol) and, for our two binaries, by the innermost "
                  "addr2line inline frame (source file) too; period is the "
                  "event count of the samples",
        "cycles": sum(v["cycles:u"]["period"] for v in symbols.values()),
        "instructions": sum(v["instructions:u"]["period"] for v in symbols.values()),
        "samples": samples,
        "samples_instructions": instructions,
        "symbols": [{"dso": k.split("\t", 1)[0], "symbol": k.split("\t", 1)[1],
                     **v} for k, v in sorted(
                         symbols.items(),
                         key=lambda kv: -kv[1]["cycles:u"]["period"])],
        "source": [{"dso": k.split("\t")[0], "file": k.split("\t")[1],
                    "symbol": k.split("\t", 2)[2], **v} for k, v in sorted(
                        source.items(),
                        key=lambda kv: -kv[1]["cycles:u"]["period"])],
    }


def write_profile(path, cell, side, repeat, tables):
    symbols, source = {}, {}
    for table in tables:
        for row in table["symbols"]:
            add(symbols, "cycles:u", row["cycles:u"]["period"],
                f"{row['dso']}\t{row['symbol']}",
                row["cycles:u"]["samples"])
            add(symbols, "instructions:u", row["instructions:u"]["period"],
                f"{row['dso']}\t{row['symbol']}",
                row["instructions:u"]["samples"])
        for row in table["source"]:
            add(source, "cycles:u", row["cycles:u"]["period"],
                f"{row['dso']}\t{row['file']}\t{row['symbol']}",
                row["cycles:u"]["samples"])
            add(source, "instructions:u", row["instructions:u"]["period"],
                f"{row['dso']}\t{row['file']}\t{row['symbol']}",
                row["instructions:u"]["samples"])
    payload = {
        "cell": cell, "side": side, "repeat": repeat,
        "event": tables[0]["event"], "report": tables[0]["report"],
        "cycles": sum(t["cycles"] for t in tables),
        "instructions": sum(t["instructions"] for t in tables),
        "samples": sum(t["samples"] for t in tables),
        "samples_instructions": sum(t["samples_instructions"] for t in tables),
        "symbols": [{"dso": k.split("\t", 1)[0], "symbol": k.split("\t", 1)[1],
                     **v} for k, v in sorted(
                         symbols.items(),
                         key=lambda kv: -kv[1]["cycles:u"]["period"])],
        "source": [{"dso": k.split("\t")[0], "file": k.split("\t")[1],
                    "symbol": k.split("\t", 2)[2], **v} for k, v in sorted(
                        source.items(),
                        key=lambda kv: -kv[1]["cycles:u"]["period"])],
    }
    path.write_text(json.dumps(payload, indent=1) + "\n")


def run_mode(mode, cells, repeats, work):
    kind = "plain" if mode in ("time", "stat", "arms", "wall") else "debug"
    rows = []
    tables = {}
    sides = ("base", "cand") if mode in ("arms", "wall") else SIDES
    for repeat in range(1, repeats + 1):
        for cell in cells:
            for side in sides:
                argv = command(side, BINARIES[kind][side], CELLS[cell]["fen"])
                prefix = []
                data = None
                if mode == "profile":
                    data = work / "perf" / f"{cell}-{side}-{repeat}.data"
                    data.parent.mkdir(parents=True, exist_ok=True)
                    prefix = ["perf", "record", "-q", "-e", ",".join(EVENTS),
                              "-F", str(FREQUENCY), "-o", str(data), "--"]
                if mode == "stat":
                    row = perf_stat(argv, STAT_EVENTS)
                elif mode == "wall":
                    row = execute(argv)
                elif mode == "arms":
                    row = perf_stat(argv, ("instructions:u",))
                else:
                    row = execute(prefix + argv)
                row.update({"id": cell, "side": side, "repeat": repeat,
                            "binary": kind, "command": argv})
                if mode == "profile":
                    table = parse_profile(data, cell, side, repeat)
                    write_profile(
                        HERE / "profiles" / f"{cell}-{side}-r{repeat}.json",
                        cell, side, repeat, [table])
                    agg = tables.setdefault((cell, side), [])
                    agg.append(table)
                    row["cycles"] = table["cycles"]
                    row["instructions"] = table["instructions"]
                    row["samples"] = table["samples"]
                print(f"{mode} r{repeat} {cell} {side}: {row['wall_s']} s, "
                      f"nodes {row['nodes']}, mate {row['mate']}"
                      + (f", {row.get('counts')}" if "counts" in row else "")
                      + (f", {row['samples']} cycles samples" if "samples" in row else ""),
                      flush=True)
                rows.append(row)
    for (cell, side), agg in tables.items():
        write_profile(HERE / "profiles" / f"{cell}-{side}.json", cell, side,
                      0, agg)
    return rows


def reparse(work):
    path = HERE / "profile.json"
    data = json.loads(path.read_text())
    tables = {}
    for row in data["rows"]:
        data_file = work / "perf" / f"{row['id']}-{row['side']}-{row['repeat']}.data"
        table = parse_profile(data_file, row["id"], row["side"], row["repeat"])
        row["cycles"] = table["cycles"]
        row["instructions"] = table["instructions"]
        row["samples"] = table["samples"]
        tables.setdefault((row["id"], row["side"]), []).append(table)
    for (cell, side), agg in tables.items():
        write_profile(HERE / "profiles" / f"{cell}-{side}.json", cell, side,
                      0, agg)
    meta = {k: v for k, v in data.items() if k != "rows"}
    meta["rows"] = data["rows"]
    meta["reparsed"] = True
    (HERE / "profile.json").write_text(json.dumps(meta, indent=1) + "\n")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=("time", "debug", "profile", "stat",
                                         "arms", "wall", "parse"))
    parser.add_argument("--cells", default=",".join(CELLS))
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--tag", default=None)
    parser.add_argument("--candidate", default=None)
    parser.add_argument("--work", default=str(WORK))
    args = parser.parse_args()
    work = Path(args.work)
    cells = [c for c in args.cells.split(",") if c]
    for cell in cells:
        if cell not in CELLS:
            raise SystemExit(f"unknown cell: {cell}")
    if args.mode == "parse":
        return reparse(work)
    if args.mode == "profile":
        cells = [c for c in cells if c in PROFILE_CELLS]
    if args.mode in ("arms", "wall"):
        if not args.candidate or not args.tag:
            raise SystemExit(f"{args.mode} needs --candidate and --tag")
        BINARIES["plain"]["base"] = BINARIES["plain"]["cand"]
        BINARIES["plain"]["cand"] = Path(args.candidate)
    rows = run_mode(args.mode, cells, args.repeats, work)
    name = args.mode if args.mode != "arms" else f"arms-{args.tag}"
    payload = {
        "mode": args.mode, "tag": args.tag,
        "date": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "cells": cells, "repeats": args.repeats,
        "binaries": {kind: {side: str(path) for side, path in sides.items()}
                     for kind, sides in BINARIES.items()},
        "rows": rows,
    }
    (HERE / f"{name}.json").write_text(json.dumps(payload, indent=1) + "\n")


if __name__ == "__main__":
    main()
