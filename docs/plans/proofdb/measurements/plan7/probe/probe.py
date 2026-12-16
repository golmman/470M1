"""One-off plan 7 cold-store probe.

It measures no-db and fresh-db prove runs on the two report-6 one-thread
misses with wall, utime/stime, counters and database stats.  It is a one-off
rather than an extension of bench/proofdb.py because it also runs scratch
diagnostic builds that split the cost by phase; the reusable cold/warm
workloads stay in bench/proofdb.py (PD22).
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
sys.path.insert(0, str(REPO / "bench"))
import runs  # noqa: E402
from run_bench import last_json, sha256  # noqa: E402

CELLS = {
    "8ac94bdaadd9": "rnb1kbnr/pppp2pp/8/4pp2/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
    "c2bf494a61e0": "rnb1kbnr/ppppq1pp/8/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
}


def run_one(binary, fen, db_path, proofs_path, cpu):
    args = ["--seconds", "10", "--memory", "192", "--seed", "0",
            "--threads", "1", "--json"]
    if db_path is not None:
        args += ["--db", str(db_path)]
    if proofs_path is not None:
        args += ["--proofs", str(proofs_path)]
    argv = [str(binary), "prove", fen, *args]
    if shutil.which("taskset"):
        argv = ["taskset", "-c", str(cpu), *argv]
    before = runs._rusage()
    start = time.monotonic()
    done = subprocess.run(argv, capture_output=True, text=True, check=False)
    wall = time.monotonic() - start
    after = runs._rusage()
    row = last_json(done.stdout)
    out = {
        "wall_s": round(wall, 4),
        "utime_s": round(after[1] - before[1], 4),
        "stime_s": round(after[2] - before[2], 4),
        "user_sys_s": round((after[1] - before[1]) + (after[2] - before[2]), 4),
        "minflt": after[0] - before[0],
        "returncode": done.returncode,
        "found": row.get("found"),
        "mate": row.get("mate"),
        "nodes": row.get("nodes"),
        "child_evals": row.get("child_evals"),
        "expansions": row.get("expansions"),
        "db": row.get("db"),
        "stderr": done.stderr.strip()[-1000:] or None,
    }
    if db_path is not None and Path(db_path).is_file():
        out["db_bytes"] = Path(db_path).stat().st_size
        out["db_sha256"] = sha256(Path(db_path))
        done = subprocess.run([str(binary), "db", "stats", str(db_path), "--json"],
                              capture_output=True, text=True, check=False)
        out["stats"] = last_json(done.stdout)
    if proofs_path is not None and Path(proofs_path).is_file():
        out["proof_sha256"] = sha256(Path(proofs_path))
    return out


def main(argv=None):
    p = argparse.ArgumentParser()
    p.add_argument("--bin", required=True)
    p.add_argument("--label", required=True)
    p.add_argument("--repeats", type=int, default=1)
    p.add_argument("--cpu", default="4")
    p.add_argument("--scratch", default="/tmp/470M1-plan7-scratch")
    p.add_argument("--out", required=True)
    p.add_argument("--modes", default="no-db,fresh-db")
    p.add_argument("--cells", default="8ac94bdaadd9,c2bf494a61e0")
    args = p.parse_args(argv)
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    scratch = Path(args.scratch) / args.label
    result = {
        "label": args.label,
        "binary": str(args.bin),
        "binary_sha256": sha256(Path(args.bin)),
        "cpu": args.cpu,
        "repeats": args.repeats,
        "seconds": 10, "memory": 192, "seed": 0,
        "runs": [],
    }
    for cid in args.cells.split(","):
        fen = CELLS[cid]
        for mode in args.modes.split(","):
            for repeat in range(args.repeats):
                db_path = None
                proofs = None
                if mode != "no-db":
                    db_path = scratch / "db" / f"{cid}-{mode}-{repeat}.proofdb"
                    if db_path.exists():
                        db_path.unlink()
                    db_path.parent.mkdir(parents=True, exist_ok=True)
                if mode == "fresh-db-proof":
                    proofs = out.parent / "proofs" / f"{cid}-{repeat}.pvr"
                    proofs.parent.mkdir(parents=True, exist_ok=True)
                    if proofs.exists():
                        proofs.unlink()
                    db_path = scratch / "db" / f"{cid}-{mode}-{repeat}.proofdb"
                    if db_path.exists():
                        db_path.unlink()
                row = run_one(args.bin, fen, db_path, proofs, args.cpu)
                row = {"id": cid, "mode": mode, "repeat": repeat, **row}
                result["runs"].append(row)
                db = row.get("db") or {}
                print(f"{args.label} {cid} {mode} #{repeat}: wall="
                      f"{row['wall_s']:.3f}s u+s={row['user_sys_s']:.3f}s "
                      f"found={row['found']} added={db.get('entries_added')}",
                      flush=True)
    out.write_text(json.dumps(result, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
