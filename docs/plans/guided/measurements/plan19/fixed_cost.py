#!/usr/bin/env python3
"""Fixed-cost probe beside plan19's stall test: what the system time is.

The stall test reads a fixed ~9-10 ms of system time and ~4,000-5,000 minor
faults on every run, so on the shortest cells it is most of the wall. This
probe splits that fixed cost into the exec of the 73 MB bundled binary, the
192 MB search's allocation, and the search itself.

Cases, 10 interleaved repeats on `e026` and `4445`:
  version           the exec floor, no search
  mem192            the product split (128 MB table, 63 MB proofs, 1 MB memo)
  mem1              `--memory 1` (no table, 1 MB proofs) at the same work
  mem192 evals 1    the product split, the search stopped after one eval
  mem1 evals 1      `--memory 1`, the search stopped after one eval

The `evals 1` pair holds the tree at the root and changes only the memory
plan, so its wall difference is the allocation's fixed cost.
"""
import json
import resource
import statistics
import subprocess
import time
from pathlib import Path

BASE = Path("/tmp/470M1-plan19/bin/base")
CELLS = {
    "4445f150cfad": "rnbq1bnr/pp1ppkpp/2p2p2/1N6/8/5N2/PPPPPPPP/R1BQKB1R w KQ - 0 1",
    "e026f93c8241": "rnbqkbnr/pp2p1pp/2p5/3p1pN1/4P3/2N5/PPPP1PPP/R1BQKB1R w KQkq - 0 1",
}
REPEATS = 10


def usage() -> tuple[int, float, float]:
    u = resource.getrusage(resource.RUSAGE_CHILDREN)
    return u.ru_minflt, u.ru_utime, u.ru_stime


def run(argv: list[str]) -> dict:
    before = usage()
    start = time.monotonic()
    done = subprocess.run(["taskset", "-c", "1", *argv], capture_output=True,
                          text=True, check=False)
    wall = time.monotonic() - start
    after = usage()
    row = {}
    for line in reversed(done.stdout.splitlines()):
        if line.startswith("{"):
            row = json.loads(line)
            break
    return {
        "wall_s": wall,
        "ms": row.get("ms"),
        "found": row.get("found"),
        "minflt": after[0] - before[0],
        "utime_s": after[1] - before[1],
        "stime_s": after[2] - before[2],
        "returncode": done.returncode,
    }


rows = []
for repeat in range(1, REPEATS + 1):
    cases = [("version", [str(BASE), "--version"])]
    for cell_id, fen in CELLS.items():
        for memory, evals in ((192, None), (1, None), (192, 1), (1, 1)):
            name = f"{cell_id}-mem{memory}" + ("-evals1" if evals else "")
            argv = [str(BASE), "prove", fen, "--seconds", "10",
                    "--memory", str(memory), "--json"]
            if evals:
                argv += ["--evals", str(evals)]
            cases.append((name, argv))
    for name, argv in cases:
        row = run(argv)
        row.update({"case": name, "repeat": repeat})
        rows.append(row)
        print(f"{repeat:2d} {name:26s} wall={row['wall_s']:.4f} "
              f"minflt={row['minflt']} stime={row['stime_s']:.4f}", flush=True)

summary = {}
for name in {row["case"] for row in rows}:
    group = [row for row in rows if row["case"] == name]
    walls = [row["wall_s"] for row in group]
    summary[name] = {
        "wall_median": statistics.median(walls),
        "stime_median": statistics.median([r["stime_s"] for r in group]),
        "minflt_median": statistics.median([r["minflt"] for r in group]),
        "system_share": statistics.median([r["stime_s"] for r in group])
        / statistics.median(walls),
    }

fixed = {}
for cell_id in CELLS:
    big = summary[f"{cell_id}-mem192-evals1"]["wall_median"]
    small = summary[f"{cell_id}-mem1-evals1"]["wall_median"]
    fixed[cell_id] = {
        "mem192_evals1_wall_s": big,
        "mem1_evals1_wall_s": small,
        "allocation_cost_s": big - small,
        "minflt_difference": summary[f"{cell_id}-mem192-evals1"]["minflt_median"]
        - summary[f"{cell_id}-mem1-evals1"]["minflt_median"],
    }

out = {"repeats": REPEATS, "rows": rows, "summary": summary,
       "allocation_cost": fixed}
Path(__file__).with_name("fixed_cost.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps({"summary": summary, "allocation_cost": fixed}, indent=2))
