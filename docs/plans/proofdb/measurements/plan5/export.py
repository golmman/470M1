#!/usr/bin/env python3
"""One-off B5 evidence: cold `prove --db`, then `db export` for the three
guard cells and one strong cell, with every exported `.pvr` checked by our
checker, the walk (`line`) and `provari check`. Records headers, entries_used,
verdicts and database bytes; also exercises compact's export-byte identity.
No bench tool reads `--db` or exports proofs yet (PD22 one-off note)."""
import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

repo = Path(__file__).resolve().parents[5]
out = Path(__file__).resolve().parent
binary = Path(sys.argv[1])
oracle = Path(sys.argv[2])


def cells(set_name, ids):
    data = json.loads((repo / "bench/sets" / set_name).read_text())
    by_id = {cell["id"]: cell for cell in data["cells"]}
    return [by_id[cell_id] for cell_id in ids]


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


guard = cells("guard.json", json.loads((repo / "bench/sets/guard.json").read_text())["strong"])
strong = cells("best-v1.json", ["4445f150cfad"])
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


def db_stats(db):
    rc, row, err = run_json([str(binary), "db", "stats", str(db), "--json"])
    assert rc == 0 and row, (rc, err)
    return row


def db_verify(db):
    rc, row, err = run_json([str(binary), "db", "verify", str(db), "--json"])
    assert rc == 0 and row and row["ok"], (rc, err)
    return row


out.mkdir(parents=True, exist_ok=True)
(out / "proofs").mkdir(parents=True, exist_ok=True)
results = []
for cell in guard + strong:
    cid, fen = cell["id"], cell["fen"]
    role = "guard" if cell in guard else "strong"
    with tempfile.TemporaryDirectory(prefix="470m1-plan5-db-") as tmp:
        db = Path(tmp) / f"{cid}.proofdb"
        cold_rc, cold, cold_err = run_json([
            str(binary), "prove", fen, "--guide", "hand", "--threads", "1",
            "--json", "--db", str(db),
        ])
        assert cold_rc == 0 and cold and cold["found"], (cid, cold_rc, cold_err)
        assert db.is_file(), cid
        db_after_prove = sha256(db)
        stats = db_stats(db)
        verify = db_verify(db)

        pvr = out / "proofs" / f"{cid}.pvr"
        export_rc, exported, export_err = run_json([
            str(binary), "db", "export", str(db), fen,
            "--proofs", str(pvr), "--json",
        ])
        assert export_rc == 0 and exported and exported["written"], (
            cid, export_rc, export_err)
        assert pvr.is_file(), cid
        db_after_export = sha256(db)
        assert db_after_export == db_after_prove, cid
        assert exported["entries_used"] >= 1, cid
        assert exported["header"]["root"] == fen, (cid, exported["header"])
        pvr_header = json.loads(pvr.read_bytes().split(b"\n", 1)[0].decode())
        assert pvr_header["root"] == exported["header"]["root"], cid

        ours = check(binary, pvr)
        theirs = check(oracle, pvr)
        assert ours["exit"] == 0 and ours["valid"] is True, (cid, ours)
        assert theirs["exit"] == 0 and theirs["valid"] is True, (cid, theirs)
        line_rc, line, line_err = run_json([str(binary), "line", str(pvr)])
        assert line_rc == 0 and line, (cid, line_rc, line_err)

        compact_rc, compact, compact_err = run_json([
            str(binary), "db", "compact", str(db), "--json",
        ])
        assert compact_rc == 0 and compact and compact["compacted"], (
            cid, compact_rc, compact_err)
        pvr_after = Path(tmp) / f"{cid}-after.pvr"
        after_rc, after, after_err = run_json([
            str(binary), "db", "export", str(db), fen,
            "--proofs", str(pvr_after), "--json",
        ])
        assert after_rc == 0 and after and after["written"], (
            cid, after_rc, after_err)
        same_bytes = sha256(pvr_after) == sha256(pvr)
        assert same_bytes, cid
        stats_after = db_stats(db)

        results.append({
            "id": cid,
            "role": role,
            "fen": fen,
            "cold": {
                "found": cold["found"],
                "mate": cold["mate"],
                "nodes": cold["nodes"],
                "child_evals": cold["child_evals"],
                "entries_added": cold["db"]["entries_added"],
                "entries_loaded": cold["db"]["entries_loaded"],
                "root_hits": cold["db"]["root_hits"],
                "ignored_tail_bytes": cold["db"]["ignored_tail_bytes"],
                "compacted": cold["db"]["compacted"],
            },
            "stats": stats,
            "verify": verify,
            "export": {
                "written": exported["written"],
                "path": str(pvr),
                "header": exported["header"],
                "entries_used": exported["entries_used"],
                "config": exported["config"],
            },
            "pvr_header": pvr_header,
            "proof_sha256": sha256(pvr),
            "db_bytes": {
                "after_prove": db_after_prove,
                "after_export": db_after_export,
                "unchanged_by_export": db_after_export == db_after_prove,
            },
            "check": {"ours": ours, "provari": theirs},
            "walk": {"line_exit": line_rc, "line_won_positions": line.get("won_positions")},
            "compact": {
                **compact,
                "stats_after": stats_after,
                "export_bytes_identical": same_bytes,
            },
        })
        print(f"{cid} role={role} cold_mate={cold['mate']} "
              f"entries_used={exported['entries_used']} "
              f"both={ours['valid'] and theirs['valid']} "
              f"line={line_rc} compact_same={same_bytes}", flush=True)

(out / "results.json").write_text(json.dumps({
    "binary": str(binary),
    "binary_sha256": sha256(binary),
    "provari": str(oracle),
    "cells": results,
}, indent=2) + "\n")
