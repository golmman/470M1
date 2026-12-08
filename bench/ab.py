"""A/B wall-time comparison of two or more binaries over the same cells.

For each repeat, each cell and each side run once, one process at a time;
the side order is reversed on every other repeat (odd, 0-based). Per cell
and side: run count, found count, median wall_s and its spread, median ms
and resource use. Per cell: median-wall ratio and deltas to the first side
and whether every side's counters are identical. Top level: the geomean of
the per-cell ratios per side. Ratios and deltas do not need `found`.

A side whose full args (shared + `--side-args`) name no `--threads` gets
`--threads 1` appended; provari accepts `--threads 1`, so the rule is
uniform.

Diagnostic only: keep-rule A/Bs stay `run_bench.py --baseline-bin`. Blind
spots: medians over ~10 repeats on a shared host; the first side is the
denominator; counters_identical says nothing about which side is right.
"""

from __future__ import annotations

import argparse
import json
import shlex
import statistics
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import runs  # noqa: E402
from run_bench import geomean, sha256  # noqa: E402

COUNTERS = ("found", "mate", "nodes", "child_evals", "expansions")


def parse(argv):
    argv = list(sys.argv[1:] if argv is None else argv)
    shared = ["--seconds", "10", "--memory", "192", "--json"]
    if "--" in argv:
        cut = argv.index("--")
        shared = argv[cut + 1:]
        argv = argv[:cut]
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--side", nargs=2, action="append",
                        metavar=("NAME", "BIN"), required=True)
    parser.add_argument("--side-args", nargs=2, action="append",
                        metavar=("NAME", "ARGS"), default=[])
    parser.add_argument("--cells", nargs="+", required=True)
    parser.add_argument("--repeats", type=int, default=10)
    parser.add_argument("--cpu", default="1", help="taskset CPU list, e.g. 1, 0-3, 0,2")
    parser.add_argument("--out")
    args = parser.parse_args(argv)
    if len(args.side) < 2:
        parser.error("at least two --side")
    return args, shared


def full_args(shared, extra):
    """A side's argv; a side naming no `--threads` runs one thread."""
    args = shared + extra
    if "--threads" not in args:
        args = args + ["--threads", "1"]
    return args


def median_or_none(values):
    values = [v for v in values if v is not None]
    return statistics.median(values) if values else None


def main(argv=None):
    args, shared = parse(argv)
    side_args = {name: shlex.split(extra) for name, extra in args.side_args}
    cells = [c for spec in args.cells for c in runs.cells(spec)]
    sides = [(name, binary) for name, binary in args.side]
    full = {name: full_args(shared, side_args.get(name, []))
            for name, _ in sides}
    order = "repeat, cell, side; side order reversed on odd repeats"

    rows = []
    for repeat in range(args.repeats):
        seq = list(reversed(sides)) if repeat % 2 else sides
        for cell in cells:
            for name, binary in seq:
                row = runs.prove(binary, cell["fen"], full[name], cpu=args.cpu)
                row.update({"repeat": repeat, "cell": cell["id"],
                            "side": name})
                rows.append(row)
                print(f"r{repeat} {cell['id']} {name} "
                      f"{row['wall_s'] * 1e3:.1f} ms found={row['found']}",
                      flush=True)
                if row["returncode"] != 0:
                    print(f"ab: WARNING r{repeat} {cell['id']} {name} "
                          f"exited {row['returncode']}: {row['stderr']}",
                          file=sys.stderr, flush=True)

    per_cell = {}
    for cell in cells:
        entry = {"sides": {}}
        for name, _ in sides:
            mine = [r for r in rows
                    if r["cell"] == cell["id"] and r["side"] == name]
            walls = [r["wall_s"] for r in mine]
            entry["sides"][name] = {
                "n": len(mine),
                "found": sum(1 for r in mine if r["found"]),
                "failed": sum(1 for r in mine if r["returncode"] != 0),
                "median_wall_s": statistics.median(walls),
                "spread": (max(walls) - min(walls)) / statistics.median(walls)
                if statistics.median(walls) > 0 else 0.0,
                "median_ms": median_or_none([r["ms"] for r in mine]),
                "median_minflt": statistics.median([r["minflt"] for r in mine]),
                "median_utime_s": statistics.median(
                    [r["utime_s"] for r in mine]),
                "median_stime_s": statistics.median(
                    [r["stime_s"] for r in mine]),
            }
        first = sides[0][0]
        base_wall = entry["sides"][first]["median_wall_s"]
        base_minflt = entry["sides"][first]["median_minflt"]
        for name, _ in sides:
            s = entry["sides"][name]
            s["ratio_to_first"] = (s["median_wall_s"] / base_wall
                                   if base_wall else None)
            s["delta_wall_s"] = s["median_wall_s"] - base_wall
            s["delta_minflt"] = s["median_minflt"] - base_minflt
        mine = [r for r in rows if r["cell"] == cell["id"]]
        first_row = mine[0]
        entry["counters_identical"] = all(
            all(r.get(k) == first_row.get(k) for k in COUNTERS)
            for r in mine)
        per_cell[cell["id"]] = entry

    out = {
        "sides": {name: {"bin": str(binary), "sha256": sha256(Path(binary)),
                         "args": full[name]}
                  for name, binary in sides},
        "shared_args": shared,
        "cpu": args.cpu,
        "repeats": args.repeats,
        "order": order,
        "runs": rows,
        "cells": per_cell,
        "ratio_geomean": {
            name: geomean([per_cell[c["id"]]["sides"][name]["ratio_to_first"]
                           for c in cells])
            for name, _ in sides},
    }
    if args.out:
        Path(args.out).write_text(json.dumps(out, indent=2) + "\n")
    for name, _ in sides:
        print(f"{name}: ratio geomean {out['ratio_geomean'][name]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
