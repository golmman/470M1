#!/usr/bin/env python3
"""One-off B4 evidence: cold prefill then warm root-hit export for guard
cells and one strong cell, checking every warm `.pvr` with both checkers.
No timing claim; B6 owns warm/cold readings and no bench tool reads `--db`
yet (PD22 one-off note)."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

repo = Path(__file__).resolve().parents[5]
out = Path(__file__).resolve().parent / "warm"
binary = Path(sys.argv[1])
oracle = Path(sys.argv[2])

def cells(set_name, split):
    data = json.loads((repo / "bench/sets" / set_name).read_text())
    by_id = {c["id"]: c for c in data["cells"]}
    return [by_id[i] for i in data[split]]

guard = cells("guard.json", "strong")
strong = [c for c in cells("best-v1.json", "strong") if c["id"] == "4445f150cfad"]
assert len(guard) == 3 and len(strong) == 1

def run_json(argv):
    done = subprocess.run(argv, capture_output=True, text=True, check=False)
    rows = []
    for line in done.stdout.splitlines():
        line = line.strip()
        if line.startswith("{"):
            try:
                rows.append(json.loads(line))
            except json.JSONDecodeError:
                pass
    return done.returncode, rows[-1] if rows else None, done.stderr.strip()

def check(binary_path, pvr):
    rc, row, err = run_json([str(binary_path), "check", str(pvr)])
    return {"exit": rc, "valid": row.get("valid") if row else None, "error": err or None}

results = []
for cell in guard + strong:
    cid, fen = cell["id"], cell["fen"]
    with tempfile.TemporaryDirectory(prefix="470m1-plan4-warm-") as tmp:
        db = Path(tmp) / f"{cid}.proofdb"
        cold_args = [str(binary), "prove", fen, "--guide", "hand", "--threads", "1",
                     "--json", "--db", str(db)]
        cold_rc, cold, cold_err = run_json(cold_args)
        assert cold_rc == 0 and cold and cold["found"], (cid, cold_rc, cold_err)
        pvr = out / "proofs" / f"{cid}.pvr"
        warm_args = [str(binary), "prove", fen, "--guide", "hand", "--threads", "1",
                     "--json", "--db", str(db), "--proofs", str(pvr)]
        warm_rc, warm, warm_err = run_json(warm_args)
        assert warm_rc == 0 and warm and warm["found"], (cid, warm_rc, warm_err)
        assert db.is_file() and pvr.is_file(), cid
        assert warm["db"]["entries_loaded"] == cold["db"]["entries_added"], cid
        assert warm["db"]["root_lookups"] == 1 and warm["db"]["root_hits"] == 1, cid
        assert warm["db"]["entries_used"] >= 1 and warm["db"]["hits"] >= 1, cid
        ours = check(binary, pvr)
        theirs = check(oracle, pvr)
        assert ours["exit"] == 0 and ours["valid"] is True, (cid, ours)
        assert theirs["exit"] == 0 and theirs["valid"] is True, (cid, theirs)
        results.append({
            "id": cid,
            "role": "guard" if cell in guard else "strong",
            "fen": fen,
            "cold": {
                "found": cold["found"],
                "mate": cold["mate"],
                "nodes": cold["nodes"],
                "entries_added": cold["db"]["entries_added"],
            },
            "warm": {
                "found": warm["found"],
                "mate": warm["mate"],
                "nodes": warm["nodes"],
                "child_evals": warm["child_evals"],
                "db": warm["db"],
            },
            "proof_sha256": __import__("hashlib").sha256(pvr.read_bytes()).hexdigest(),
            "check": {"ours": ours, "provari": theirs},
        })
        print(f"{cid} cold={cold['nodes']} warm_nodes={warm['nodes']} "
              f"root_hits={warm['db']['root_hits']} hits={warm['db']['hits']} "
              f"both={ours['valid'] and theirs['valid']}", flush=True)

(out / "results.json").write_text(json.dumps({"binary": str(binary),
                                              "binary_sha256": __import__("hashlib").sha256(binary.read_bytes()).hexdigest(),
                                              "provari": str(oracle),
                                              "cells": results}, indent=2) + "\n")
