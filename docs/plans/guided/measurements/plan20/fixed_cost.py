#!/usr/bin/env python3
"""Plan 20 gate 6: the allocation's fixed cost, base against prototype.

The `--evals 1` pair holds the tree at the root and changes only the memory
plan: the 192 MB product split against `--memory 1`. The wall difference is
the cost of writing the table, filter and proof shares before the search
starts. The prototype allocates them zeroed, so the kernel supplies pages on
first write and this probe (which writes almost none) should not pay it.

10 interleaved repeats on `e026` and `4445`, each binary, one process at a
time on CPU 1. `zeroed` is option A (`alloc_zeroed`), which fails because Rust
zeroes an over-aligned allocation itself; `mapped` is option B (anonymous
`mmap`), the adopted prototype.
"""
import json
import resource
import statistics
import subprocess
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
BINS = {
    "base": Path("/tmp/470M1-plan20/bin/base"),
    "zeroed": Path("/tmp/470M1-plan20/bin/proto"),
    "mapped": Path("/tmp/470M1-plan20/bin/proto2"),
}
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
    cases = []
    for binary, path in BINS.items():
        cases.append((f"{binary}-version", [str(path), "--version"]))
        for cell_id, fen in CELLS.items():
            for memory in (192, 1):
                name = f"{binary}-{cell_id}-mem{memory}-evals1"
                argv = [str(path), "prove", fen, "--seconds", "10",
                        "--memory", str(memory), "--evals", "1", "--json"]
                cases.append((name, argv))
    for name, argv in cases:
        row = run(argv)
        row.update({"case": name, "repeat": repeat})
        rows.append(row)
        print(f"{repeat:2d} {name:36s} wall={row['wall_s']:.4f} "
              f"minflt={row['minflt']} stime={row['stime_s']:.4f}", flush=True)

summary = {}
for name in {row["case"] for row in rows}:
    group = [row for row in rows if row["case"] == name]
    walls = [row["wall_s"] for row in group]
    summary[name] = {
        "wall_median": statistics.median(walls),
        "wall_spread": (max(walls) - min(walls)) / statistics.median(walls),
        "stime_median": statistics.median([r["stime_s"] for r in group]),
        "minflt_median": statistics.median([r["minflt"] for r in group]),
    }

fixed = {}
for binary in BINS:
    fixed[binary] = {}
    for cell_id in CELLS:
        big = summary[f"{binary}-{cell_id}-mem192-evals1"]
        small = summary[f"{binary}-{cell_id}-mem1-evals1"]
        fixed[binary][cell_id] = {
            "mem192_evals1_wall_s": big["wall_median"],
            "mem1_evals1_wall_s": small["wall_median"],
            "allocation_cost_s": big["wall_median"] - small["wall_median"],
            "minflt_difference": big["minflt_median"] - small["minflt_median"],
        }

out = {"repeats": REPEATS, "rows": rows, "summary": summary,
       "allocation_cost": fixed}
(HERE / "fixed_cost.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps({"summary": summary, "allocation_cost": fixed}, indent=2))
