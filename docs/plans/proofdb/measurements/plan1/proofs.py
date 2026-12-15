#!/usr/bin/env python3
"""Plan 1 corpus proof generator and checker.

One-off: the plan needs one proof for every best-v1 cell (strong and
held-out), which `bench/run_bench.py` does not write (its claim pass runs
only the claimed cells of a timed row). It drives the release binary at
--threads 1, cap 10 s, 192 MB, seed 0, pinned to CPU 4, then checks every
proof with 470MI check and provari check. Writes results.json beside the
proofs; no raw transcripts.
"""
import json, subprocess, time, sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[5]
M = Path(__file__).resolve().parent
OUT = M / "proofs"
BIN = REPO / "target/release/470MI"
PROVARI = Path("/tmp/470M1-oracle/provari/target/release/provari")
SET = REPO / "bench/sets/best-v1.json"

def last_json(text):
    for line in reversed(text.splitlines()):
        line = line.strip()
        if line.startswith("{"):
            try:
                return json.loads(line)
            except json.JSONDecodeError:
                pass
    return {}

cells = json.loads(SET.read_text())
OUT.mkdir(parents=True, exist_ok=True)
results = []
for cell in cells["cells"]:
    cid, fen = cell["id"], cell["fen"]
    proof = OUT / f"{cid}.pvr"
    if proof.exists():
        proof.unlink()
    cmd = ["taskset", "-c", "4", str(BIN), "prove", fen,
           "--seconds", "10", "--memory", "192", "--seed", "0",
           "--threads", "1", "--proofs", str(proof), "--json"]
    started = time.monotonic()
    run = subprocess.run(cmd, capture_output=True, text=True, check=False)
    wall = time.monotonic() - started
    parsed = last_json(run.stdout)
    row = {
        "id": cid, "fen": fen, "exit": run.returncode,
        "wall_s": round(wall, 4), "result": parsed,
        "proof": str(proof.relative_to(M)) if proof.exists() else None,
        "proof_bytes": proof.stat().st_size if proof.exists() else None,
    }
    if proof.exists():
        ours = subprocess.run([str(BIN), "check", str(proof)],
                              capture_output=True, text=True, check=False)
        theirs = subprocess.run([str(PROVARI), "check", str(proof)],
                                capture_output=True, text=True, check=False)
        row["ours"] = {"exit": ours.returncode,
                       "verdict": last_json(ours.stdout + ours.stderr)}
        row["theirs"] = {"exit": theirs.returncode,
                         "verdict": last_json(theirs.stdout + theirs.stderr)}
    results.append(row)
    print(f"{cid}: found={row['result'].get('found')} "
          f"proof={bool(proof.exists())} wall={row['wall_s']} "
          f"ours={row.get('ours',{}).get('verdict',{}).get('valid')} "
          f"theirs={row.get('theirs',{}).get('verdict',{}).get('valid')}",
          flush=True)
    (M / "proofs" / "results.json").write_text(json.dumps(results, indent=2) + "\n")

summary = {
    "cells": len(results),
    "proved": sum(1 for r in results if r["proof"]),
    "unproved": [r["id"] for r in results if not r["proof"]],
    "accepted_both": sum(1 for r in results if r.get("ours",{}).get("verdict",{}).get("valid") is True and r.get("theirs",{}).get("verdict",{}).get("valid") is True),
    "rejected": [r["id"] for r in results if r["proof"] and not (r.get("ours",{}).get("verdict",{}).get("valid") is True and r.get("theirs",{}).get("verdict",{}).get("valid") is True)],
}
(M / "proofs" / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps(summary, indent=2))
