"""One-off scale probe for openings plan 1 (PD22: no reusable tool fits yet).

This script drives one `470MI prove` at a time, tees stderr progress to a
parsed per-second series (never a raw transcript), records the final JSON,
wall, exit code, proof-database stats/verify and any found proof's checker
verdicts.  It books no row and claims no win without both checkers.

Blind spots: one host, one binary and the caps passed on the command line;
progress counters are the 1-second compact log values (rounded to 0.1M and
whole percent), so exact totals are the final JSON; the database is removed
after its recorded stats/verify unless asked to keep it.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
sys.path.insert(0, str(REPO / "bench"))
import runs  # noqa: E402
from run_bench import last_json  # noqa: E402

DEFAULT_BIN = str(REPO / "target/release/470MI")
PROVARI = "/tmp/470M1-oracle/provari/target/release/provari"
PROGRESS_RE = re.compile(
    r"^(?P<elapsed>[0-9]+(?:\.[0-9]+)?)s info prove: "
    r"(?P<nodes>[0-9]+(?:\.[0-9]+)?[kM]?) nodes "
    r"(?P<rate>[0-9]+(?:\.[0-9]+)?[kM]?)/s "
    r"root (?:(?P<p>[0-9]+)/(?P<d>[0-9]+)|-) "
    r"table (?P<table>[0-9]+)% proofs (?P<proofs>[0-9]+)%"
    r"(?: iteration (?P<iteration>[0-9]+))?"
    r"(?P<full> proofs full)?$"
)


def compact_number(text: str) -> float:
    """The approximate value of a compact log count and a lower bound."""
    if text.endswith("M"):
        value = float(text[:-1]) * 1_000_000.0
        return value, value - 50_000.0
    if text.endswith("k"):
        value = float(text[:-1]) * 1_000.0
        return value, value - 500.0
    value = float(text)
    return value, value


def parse_progress(line: str) -> dict | None:
    match = PROGRESS_RE.match(line.strip())
    if not match:
        return None
    nodes, nodes_low = compact_number(match.group("nodes"))
    rate, _ = compact_number(match.group("rate"))
    root = None
    if match.group("p") is not None:
        root = [int(match.group("p")), int(match.group("d"))]
    return {
        "elapsed_s": float(match.group("elapsed")),
        "nodes": int(round(nodes)),
        "nodes_lower": int(round(nodes_low)),
        "rate": int(round(rate)),
        "root": root,
        "table_fill": int(match.group("table")) / 100.0,
        "proofs_fill": int(match.group("proofs")) / 100.0,
        "iteration": (int(match.group("iteration"))
                      if match.group("iteration") is not None else None),
        "proofs_full": bool(match.group("full")),
    }


def check_proof(binary: str, path: Path) -> dict:
    ours = subprocess.run([binary, "check", str(path)],
                          capture_output=True, text=True, check=False)
    theirs = subprocess.run([PROVARI, "check", str(path)],
                            capture_output=True, text=True, check=False)
    ours_row = last_json(ours.stdout + "\n" + ours.stderr)
    theirs_row = last_json(theirs.stdout + "\n" + theirs.stderr)
    return {
        "470MI": {"exit": ours.returncode, "valid": ours_row.get("valid")},
        "provari": {"exit": theirs.returncode,
                    "valid": theirs_row.get("valid")},
    }


def db_command(binary: str, sub: str, path: Path) -> dict:
    done = subprocess.run([binary, "db", sub, str(path), "--json"],
                          capture_output=True, text=True, check=False)
    return {
        "exit": done.returncode,
        "row": last_json(done.stdout),
        "stderr": done.stderr.strip()[-500:] or None,
    }


def run_one(args: argparse.Namespace) -> dict:
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    work = Path(args.work_dir)
    work.mkdir(parents=True, exist_ok=True)
    db = Path(args.db) if args.db else work / "probe.proofdb"
    pvr = Path(args.proofs) if args.proofs else work / "probe.pvr"
    if args.fresh_db:
        for path in (db, pvr):
            if path.exists():
                path.unlink()
    if db.exists() and args.fresh_db:
        raise SystemExit(f"probe: database still present: {db}")
    if pvr.exists():
        pvr.unlink()

    cpus = os.cpu_count() or 1
    cpu = args.cpu if args.cpu is not None else f"0-{cpus - 1}"
    prove_args = [
        "prove", args.fen,
        "--seconds", str(args.seconds),
        "--memory", str(args.memory),
        "--db", str(db),
        "--proofs", str(pvr),
        "--json",
    ]
    argv = [args.binary, *prove_args]
    if shutil.which("taskset"):
        argv = ["taskset", "-c", cpu, *argv]
    series: list[dict] = []
    non_progress: list[str] = []
    started = time.monotonic()
    proc = subprocess.Popen(argv, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                            text=True, errors="replace", bufsize=1)
    assert proc.stderr is not None and proc.stdout is not None
    for raw in proc.stderr:
        line = raw.rstrip("\n")
        sample = parse_progress(line)
        if sample is not None:
            series.append(sample)
        elif line.strip():
            non_progress.append(line)
            if len(non_progress) > 20:
                non_progress.pop(0)
    stdout = proc.stdout.read()
    returncode = proc.wait()
    wall = time.monotonic() - started
    final = last_json(stdout)

    errors: list[str] = []
    if returncode != 0:
        errors.append(f"exit code {returncode}")
    if not final:
        errors.append("missing final JSON")
    if not series:
        errors.append("no progress samples parsed")
    for i, sample in enumerate(series):
        if i and sample["elapsed_s"] < series[i - 1]["elapsed_s"]:
            errors.append(f"elapsed decreased at sample {i}")
        if i and sample["nodes"] < series[i - 1]["nodes"]:
            errors.append(f"nodes decreased at sample {i}")
        for key in ("table_fill", "proofs_fill"):
            if not 0.0 <= sample[key] <= 1.0:
                errors.append(f"{key} out of range at sample {i}")
    if series and final:
        last = series[-1]
        if final.get("nodes", 0) < last["nodes_lower"]:
            errors.append("final nodes below last sample's lower bound")
        if (final.get("child_evals") is not None
                and final.get("expansions") is not None
                and final.get("ms") is not None):
            pass
    if errors:
        result = {
            "name": args.name, "label": args.label, "fen": args.fen,
            "seconds": args.seconds, "memory_mb": args.memory,
            "cpu": cpu, "argv": argv, "wall_s": round(wall, 4),
            "exit_code": returncode, "series": series,
            "final_json": final, "log_tail": non_progress[-5:],
            "errors": errors,
        }
        (out_dir / f"{args.name}.json").write_text(
            json.dumps(result, indent=2) + "\n")
        raise SystemExit(f"probe: {args.name} failed gate: {errors}")

    stats = verify = None
    db_exists = db.is_file()
    db_bytes = db.stat().st_size if db_exists else None
    if db_exists:
        stats = db_command(args.binary, "stats", db)
        verify = db_command(args.binary, "verify", db)
        if stats["exit"] != 0 or stats["row"].get("health", {}).get(
                "status") != "ok":
            errors.append("db stats failed")
        if verify["exit"] != 0 or verify["row"].get("ok") is not True:
            errors.append("db verify failed")
    else:
        errors.append("database file missing after run")

    found = bool(final.get("found"))
    proof = None
    proof_copy = None
    if found:
        if not pvr.is_file():
            errors.append("found win without proof file")
        else:
            proof = {
                "temp_path": str(pvr),
                "sha256": runs.sha256(pvr),
                "bytes": pvr.stat().st_size,
                "check": check_proof(args.binary, pvr),
            }
            verdict = proof["check"]
            if all(v.get("valid") is True for v in verdict.values()):
                proofs_dir = out_dir / "proofs"
                proofs_dir.mkdir(parents=True, exist_ok=True)
                dest = proofs_dir / f"{args.name}.pvr"
                shutil.copy2(pvr, dest)
                proof_copy = {
                    "path": str(dest.relative_to(out_dir)),
                    "sha256": runs.sha256(dest),
                    "bytes": dest.stat().st_size,
                }
            else:
                errors.append("found proof rejected by a checker")

    if db_exists and args.delete_db:
        db.unlink()
    if pvr.exists():
        pvr.unlink()

    full_seen = any(s["proofs_full"] for s in series)
    full_hit = full_seen or "proofs filled" in str(final.get("error") or "")
    full_time = (next((s["elapsed_s"] for s in series
                       if s["proofs_full"]), None)
                 if full_seen else
                 (round(final["ms"] / 1000.0, 3)
                  if full_hit and final.get("ms") is not None else None))
    result = {
        "name": args.name,
        "label": args.label,
        "fen": args.fen,
        "seconds": args.seconds,
        "memory_mb": args.memory,
        "cpu": cpu,
        "argv": argv,
        "wall_s": round(wall, 4),
        "exit_code": returncode,
        "series": series,
        "final_json": final,
        "log_tail": non_progress[-5:],
        "samples": len(series),
        "proofs_full_seen": full_seen,
        "first_proofs_full_s": next(
            (s["elapsed_s"] for s in series if s["proofs_full"]), None),
        "proofs_full_hit": full_hit,
        "proofs_full_time_s": full_time,
        "db": {
            "path": str(db),
            "existed": db_exists,
            "file_bytes": db_bytes,
            "deleted_after_stats": bool(args.delete_db and db_exists),
            "stats": stats,
            "verify": verify,
        },
        "proof": proof,
        "proof_copy": proof_copy,
        "errors": errors,
    }
    (out_dir / f"{args.name}.json").write_text(
        json.dumps(result, indent=2) + "\n")
    print(json.dumps({
        "name": args.name,
        "wall_s": result["wall_s"],
        "exit_code": returncode,
        "samples": len(series),
        "proofs_full_seen": result["proofs_full_seen"],
        "first_proofs_full_s": result["first_proofs_full_s"],
        "proofs_full_hit": result["proofs_full_hit"],
        "proofs_full_time_s": result["proofs_full_time_s"],
        "final": {k: final.get(k) for k in
                  ("found", "mate", "nodes", "child_evals", "expansions",
                   "ms", "root", "error")},
        "db_stats": (stats or {}).get("row"),
        "db_verify_ok": (verify or {}).get("row", {}).get("ok"),
        "db_file_bytes": db_bytes,
        "proof_copy": proof_copy,
        "errors": errors,
    }, indent=2))
    if errors:
        raise SystemExit(f"probe: {args.name} gate errors: {errors}")
    return result


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--name", required=True)
    parser.add_argument("--label", default="")
    parser.add_argument("--fen", required=True)
    parser.add_argument("--seconds", type=float, required=True)
    parser.add_argument("--memory", type=int, required=True)
    parser.add_argument("--cpu", default=None)
    parser.add_argument("--binary", default=DEFAULT_BIN)
    parser.add_argument("--out-dir", default=str(HERE))
    parser.add_argument("--work-dir", default="/tmp/470m1-plan1-probe")
    parser.add_argument("--db", default=None)
    parser.add_argument("--proofs", default=None)
    parser.add_argument("--fresh-db", action="store_true")
    parser.add_argument("--delete-db", action="store_true")
    args = parser.parse_args()
    run_one(args)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
