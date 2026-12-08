"""Reading 5: threaded stress claims, every repeat's proof through both checkers.

One-off (PD22): `run_bench.py --claim` checks one proof per cell and
`ab.py` reuses one proof path per run, so neither checks every repeat's
`.pvr`. For each cell of the given set parts and each repeat, one
`470MI prove FEN --threads N --seconds 10 --memory 192 --json --proofs P`
under `taskset -c CPUS`, then `470MI check P` and `provari check P`. A found
win whose proof either checker rejects is a veto; a run longer than cap + 1 s
is an overrun. Exit 1 on any veto, missing proof, panic or overrun.

Blind spots: counters are not compared (threaded runs vary); a censored run
claims nothing and is only counted; proofs are kept outside the repository.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[5]
sys.path.insert(0, str(REPO / "bench"))
import runs  # noqa: E402
from run_bench import sha256  # noqa: E402


def verdict(argv: list[str]) -> bool | None:
    done = subprocess.run(argv, capture_output=True, text=True, check=False)
    return runs.last_json(done.stdout + done.stderr).get("valid")


def main() -> int:
    p = argparse.ArgumentParser()
    p.add_argument("--bin", required=True)
    p.add_argument("--provari", default="/tmp/470M1-oracle/provari/target/release/provari")
    p.add_argument("--cells", nargs="+", required=True)
    p.add_argument("--threads", type=int, default=4)
    p.add_argument("--repeats", type=int, default=3)
    p.add_argument("--cpu", default="0-3")
    p.add_argument("--cap", type=float, default=10.0)
    p.add_argument("--proofs", default="/tmp/p1/stress-proofs")
    p.add_argument("--out", required=True)
    o = p.parse_args()
    cells = [c for spec in o.cells for c in runs.cells(spec)]
    proofs = Path(o.proofs)
    proofs.mkdir(parents=True, exist_ok=True)
    rows = []
    for repeat in range(o.repeats):
        for cell in cells:
            pvr = proofs / f"{cell['id']}-r{repeat}.pvr"
            pvr.unlink(missing_ok=True)
            argv = ["taskset", "-c", o.cpu, o.bin, "prove", cell["fen"],
                    "--threads", str(o.threads), "--seconds", str(o.cap),
                    "--memory", "192", "--json", "--proofs", str(pvr)]
            start = time.monotonic()
            done = subprocess.run(argv, capture_output=True, text=True, check=False)
            wall = time.monotonic() - start
            res = runs.last_json(done.stdout)
            row = {"cell": cell["id"], "repeat": repeat, "wall_s": wall,
                   "returncode": done.returncode, "found": res.get("found"),
                   "mate": res.get("mate"), "nodes": res.get("nodes"),
                   "overrun": wall > o.cap + 1.0,
                   "panic": "panicked" in done.stderr}
            if res.get("found"):
                row["proof"] = pvr.is_file()
                if row["proof"]:
                    row["proof_sha256"] = sha256(pvr)
                    row["ours"] = verdict([o.bin, "check", str(pvr)])
                    row["provari"] = verdict([o.provari, "check", str(pvr)])
            row["veto"] = bool(res.get("found")) and not (
                row.get("proof") and row.get("ours") is True
                and row.get("provari") is True)
            rows.append(row)
            print(f"r{repeat} {cell['id']} {wall:.3f}s found={row['found']} "
                  f"mate={row['mate']} ours={row.get('ours')} "
                  f"provari={row.get('provari')}", flush=True)
    found = [r for r in rows if r["found"]]
    summary = {
        "bin": o.bin, "bin_sha256": sha256(Path(o.bin)), "threads": o.threads,
        "cpu": o.cpu, "repeats": o.repeats, "cells": len(cells),
        "runs": len(rows), "found": len(found),
        "accepted_both": sum(1 for r in found if not r["veto"]),
        "vetoes": sum(1 for r in rows if r["veto"]),
        "overruns": sum(1 for r in rows if r["overrun"]),
        "panics": sum(1 for r in rows if r["panic"]),
        "nonzero_exit": sum(1 for r in rows if r["returncode"] != 0),
        "max_wall_s": max(r["wall_s"] for r in rows),
    }
    Path(o.out).write_text(json.dumps({"summary": summary, "rows": rows}, indent=2) + "\n")
    print(json.dumps(summary, indent=2))
    bad = summary["vetoes"] or summary["overruns"] or summary["panics"] or summary["nonzero_exit"]
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
