"""Threaded stress claims: every repeat's proof through both checkers.

For each repeat of each `--cells` spec, one `470MI prove FEN --seconds CAP
--memory MB --json --proofs P` under `taskset -c CPU` when `--cpu` is given
(absent: unpinned). `--threads N` is passed only when given, so an absent
one measures the defaults. Every found run's `.pvr` goes through
`470MI check` and `provari check`; a rejection — or a missing proof — is a
veto. A run over cap + 1 s is an overrun, a clean run finding no win is a
stall, and a run past 3x its cell's median wall is a tail. The JSON at
`--out` is {"summary", "cells", "rows"}. Exit 1 on any veto, panic, overrun
or nonzero exit; stalls and tails are counted, not failed.

Blind spots: counters are not compared (threaded runs vary); medians over
few repeats on a shared host; proofs are kept outside the repository.
"""

from __future__ import annotations

import argparse
import json
import statistics
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import runs  # noqa: E402
from run_bench import sha256  # noqa: E402


def verdict(argv: list[str]) -> bool | None:
    done = subprocess.run(argv, capture_output=True, text=True, check=False)
    return runs.last_json(done.stdout + done.stderr).get("valid")


def tally(rows: list[dict], cap: float) -> dict:
    """Per-cell and total counts over the run rows."""
    cells: dict[str, list[dict]] = {}
    for row in rows:
        cells.setdefault(row["cell"], []).append(row)
    per_cell = {}
    for cid, mine in sorted(cells.items()):
        walls = [r["wall_s"] for r in mine]
        median = statistics.median(walls)
        per_cell[cid] = {
            "runs": len(mine),
            "found": sum(1 for r in mine if r["found"]),
            "stalls": sum(1 for r in mine if r["stall"]),
            "tails": sum(1 for r in mine if r["wall_s"] > 3 * median),
            "median_wall_s": median,
            "max_wall_s": max(walls),
            "vetoes": sum(1 for r in mine if r["veto"]),
        }
    totals = {
        "runs": len(rows),
        "found": sum(1 for r in rows if r["found"]),
        "accepted_both": sum(1 for r in rows if r["found"] and not r["veto"]),
        "vetoes": sum(1 for r in rows if r["veto"]),
        "stalls": sum(1 for r in rows if r["stall"]),
        "tails": sum(c["tails"] for c in per_cell.values()),
        "overruns": sum(1 for r in rows if r["wall_s"] > cap + 1),
        "panics": sum(1 for r in rows if r["panic"]),
        "nonzero_exit": sum(1 for r in rows if r["returncode"] != 0),
        "max_wall_s": max((r["wall_s"] for r in rows), default=None),
        "threads_seen": sorted({r["threads"] for r in rows
                                if r.get("threads") is not None}),
    }
    return {"cells": per_cell, "totals": totals}


def main(argv=None) -> int:
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--bin", required=True)
    p.add_argument("--provari",
                   default="/tmp/470M1-oracle/provari/target/release/provari")
    p.add_argument("--cells", nargs="+", required=True)
    p.add_argument("--threads", type=int, default=None,
                   help="absent: no --threads flag, the defaults run")
    p.add_argument("--repeats", type=int, default=10)
    p.add_argument("--cpu", default=None,
                   help="taskset CPU list, e.g. 1, 0-3; absent is unpinned")
    p.add_argument("--cap", type=float, default=10.0)
    p.add_argument("--memory", type=int, default=192)
    p.add_argument("--proofs", default="/tmp/470M1-stress")
    p.add_argument("--out", required=True)
    o = p.parse_args(argv)
    cells = [c for spec in o.cells for c in runs.cells(spec)]
    args = ["--seconds", str(o.cap), "--memory", str(o.memory), "--json"]
    if o.threads is not None:
        args += ["--threads", str(o.threads)]
    proofs = Path(o.proofs)
    proofs.mkdir(parents=True, exist_ok=True)
    rows = []
    for repeat in range(o.repeats):
        for cell in cells:
            pvr = proofs / f"{cell['id']}-r{repeat}.pvr"
            pvr.unlink(missing_ok=True)
            row = runs.prove(o.bin, cell["fen"],
                             args + ["--proofs", str(pvr)], cpu=o.cpu)
            row.update({"cell": cell["id"], "repeat": repeat})
            row["stall"] = row["returncode"] == 0 and not row["found"]
            row["overrun"] = row["wall_s"] > o.cap + 1.0
            row["panic"] = "panicked" in (row["stderr"] or "")
            if row["found"]:
                row["proof"] = pvr.is_file()
                if row["proof"]:
                    row["proof_sha256"] = sha256(pvr)
                    row["ours"] = verdict([o.bin, "check", str(pvr)])
                    row["provari"] = verdict([o.provari, "check", str(pvr)])
            row["veto"] = bool(row["found"]) and not (
                row.get("proof") and row.get("ours") is True
                and row.get("provari") is True)
            rows.append(row)
            print(f"r{repeat} {cell['id']} {row['wall_s']:.3f}s "
                  f"found={row['found']} mate={row['mate']} "
                  f"ours={row.get('ours')} provari={row.get('provari')}",
                  flush=True)
    tallied = tally(rows, o.cap)
    summary = {
        "bin": o.bin, "bin_sha256": sha256(Path(o.bin)),
        "threads": o.threads, "cpu": o.cpu, "repeats": o.repeats,
        "cells": len(cells), **tallied["totals"],
    }
    Path(o.out).write_text(json.dumps(
        {"summary": summary, "cells": tallied["cells"], "rows": rows},
        indent=2) + "\n")
    print(json.dumps(summary, indent=2))
    bad = (summary["vetoes"] or summary["overruns"] or summary["panics"]
           or summary["nonzero_exit"])
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
