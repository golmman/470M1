#!/usr/bin/env python3
"""Stall test: base (128 MB table) against c144 (144 MB table), plan19 gate 7.

The seven `goal-v1` strong cells whose reference wall is under 0.2 s, 10
interleaved repeats each, one process at a time pinned to CPU 1. Per run:
process wall, the binary's internal `ms`, and the child's `ru_minflt`,
`ru_utime` and `ru_stime` from `getrusage(RUSAGE_CHILDREN)` deltas.

Readings (pre-registered in plan19 gate 7): a stall means at least 2 of 10
`c144` runs on one cell exceed `base`'s maximum by `>= 20 ms`, or `4445`'s
median ratio is `>= 1.10`. Also reports `base`'s system-time share per cell.
"""
import json
import resource
import statistics
import subprocess
import sys
import time
from pathlib import Path

BASE = Path("/tmp/470M1-plan19/bin/base")
C144 = Path("/tmp/470M1-plan19/bin/c144")
CELLS = {
    "4445f150cfad": "rnbq1bnr/pp1ppkpp/2p2p2/1N6/8/5N2/PPPPPPPP/R1BQKB1R w KQ - 0 1",
    "4610032faa96": "rnbqkb1r/pppp2pp/7n/3P1pN1/4p3/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
    "ae8763570b09": "rnbqkbnr/pp2p1p1/2pp1p1p/6N1/4P3/2N5/PPPP1PPP/R1BQKB1R w KQkq - 0 1",
    "1eb80b92f92c": "rnbq1b1r/pp1p1kpp/2p1pp1n/8/3PP1P1/2N2N2/PPP2P1P/R1BQKB1R w KQ - 0 1",
    "9a8566095b1f": "rnbqkb1r/pp1pp1pp/5p1n/2p5/3P2P1/2N2N2/PPP1PP1P/R1BQKB1R w KQkq - 0 1",
    "c5809c3fdba1": "rnb1kb1r/pp1p3p/2p1ppp1/3P4/4PB2/8/PPP2P1P/R2QKB1R w KQkq - 0 1",
    "e026f93c8241": "rnbqkbnr/pp2p1pp/2p5/3p1pN1/4P3/2N5/PPPP1PPP/R1BQKB1R w KQkq - 0 1",
}
REPEATS = 10


def usage() -> tuple[int, float, float]:
    u = resource.getrusage(resource.RUSAGE_CHILDREN)
    return u.ru_minflt, u.ru_utime, u.ru_stime


def run(binary: Path, fen: str) -> dict:
    cmd = ["taskset", "-c", "1", str(binary), "prove", fen,
           "--seconds", "10", "--memory", "192", "--json"]
    before = usage()
    start = time.monotonic()
    done = subprocess.run(cmd, capture_output=True, text=True, check=False)
    wall = time.monotonic() - start
    after = usage()
    lines = [line for line in done.stdout.splitlines() if line.startswith("{")]
    row = json.loads(lines[-1]) if lines else {}
    return {
        "wall_s": wall,
        "ms": row.get("ms"),
        "found": row.get("found"),
        "mate": row.get("mate"),
        "nodes": row.get("nodes"),
        "child_evals": row.get("child_evals"),
        "minflt": after[0] - before[0],
        "utime_s": after[1] - before[1],
        "stime_s": after[2] - before[2],
        "returncode": done.returncode,
    }


rows = []
for repeat in range(1, REPEATS + 1):
    for cell_id, fen in CELLS.items():
        for side, binary in (("base", BASE), ("c144", C144)):
            row = run(binary, fen)
            row.update({"id": cell_id, "side": side, "repeat": repeat})
            rows.append(row)
            print(f"{repeat:2d} {cell_id} {side:4s} wall={row['wall_s']:.4f} "
                  f"ms={row['ms']} minflt={row['minflt']} "
                  f"stime={row['stime_s']:.3f}", flush=True)

readings = {}
for cell_id in CELLS:
    by = {"base": [], "c144": []}
    for row in rows:
        if row["id"] == cell_id:
            by[row["side"]].append(row)
    base_walls = [r["wall_s"] for r in by["base"]]
    c144_walls = [r["wall_s"] for r in by["c144"]]
    base_max = max(base_walls)
    over = [w for w in c144_walls if w - base_max >= 0.020]
    base_sys = sum(r["stime_s"] for r in by["base"])
    base_wall = sum(base_walls)
    c144_sys = sum(r["stime_s"] for r in by["c144"])
    c144_wall = sum(c144_walls)
    readings[cell_id] = {
        "base_walls": base_walls,
        "c144_walls": c144_walls,
        "base_median": statistics.median(base_walls),
        "c144_median": statistics.median(c144_walls),
        "median_ratio": statistics.median(c144_walls) / statistics.median(base_walls),
        "base_max": base_max,
        "c144_over_base_max_by_20ms": len(over),
        "base_system_share": base_sys / base_wall if base_wall else 0.0,
        "c144_system_share": c144_sys / c144_wall if c144_wall else 0.0,
        "base_minflt": [r["minflt"] for r in by["base"]],
        "c144_minflt": [r["minflt"] for r in by["c144"]],
        "base_ms": [r["ms"] for r in by["base"]],
        "c144_ms": [r["ms"] for r in by["c144"]],
    }

stalled = {cid: (r["c144_over_base_max_by_20ms"] >= 2) for cid, r in readings.items()}
four_ratio = readings["4445f150cfad"]["median_ratio"]
verdict = {
    "stall_cells_by_over_max": [cid for cid, s in stalled.items() if s],
    "4445_median_ratio": four_ratio,
    "stall": any(stalled.values()) or four_ratio >= 1.10,
    "system_share_lever": {cid: r["base_system_share"] for cid, r in readings.items()
                           if r["base_system_share"] >= 0.10},
}
out = {"repeats": REPEATS, "rows": rows, "cells": readings, "verdict": verdict}
Path(__file__).with_name("stall.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps(verdict, indent=2))
