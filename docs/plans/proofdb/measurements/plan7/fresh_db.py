"""Plan 7 one-thread no-db vs fresh-db counter and .pvr-byte identity."""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
sys.path.insert(0, str(REPO / "bench"))
import runs  # noqa: E402
import proofdb  # noqa: E402
from run_bench import last_json, sha256  # noqa: E402

BIN = "/tmp/470M1-bins/plan7-cand/470MI"
PROVARI = "/tmp/470M1-oracle/provari/target/release/provari"
CELLS = {
    "4445f150cfad": "rnbq1bnr/pp1ppkpp/2p2p2/1N6/8/5N2/PPPPPPPP/R1BQKB1R w KQ - 0 1",
    "8ac94bdaadd9": "rnb1kbnr/pppp2pp/8/4pp2/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
    "c2bf494a61e0": "rnb1kbnr/ppppq1pp/8/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
}
KEYS = ("found", "mate", "nodes", "child_evals", "expansions", "seed", "memo_mb")


def check(path):
    out = {}
    for name, binary in (("ours", BIN), ("provari", PROVARI)):
        done = subprocess.run([binary, "check", str(path)],
                              capture_output=True, text=True, check=False)
        row = last_json(done.stdout + "\n" + done.stderr)
        out[name] = {"exit": done.returncode, "valid": row.get("valid")}
    return out


def main():
    result = {"binary": BIN, "binary_sha256": sha256(Path(BIN)),
              "provari": PROVARI, "cells": {}}
    failed = False
    for cid, fen in CELLS.items():
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            db = tmp / "fresh.proofdb"
            pvr = tmp / "no-db.pvr"
            base = ["--seconds", "10", "--memory", "192", "--seed", "0",
                    "--threads", "1", "--json"]
            no_db = proofdb.run_prove(BIN, fen,
                                      base + ["--proofs", str(pvr)], "4")
            no_db_sha = sha256(pvr)
            pvr.unlink()
            fresh = proofdb.run_prove(
                BIN, fen, base + ["--proofs", str(pvr), "--db", str(db)],
                "4")
            stats = subprocess.run([BIN, "db", "stats", str(db), "--json"],
                                   capture_output=True, text=True, check=True)
            verify = subprocess.run([BIN, "db", "verify", str(db), "--json"],
                                    capture_output=True, text=True, check=True)
            stats_row = last_json(stats.stdout)
            verify_row = last_json(verify.stdout)
            # no-db proof sha was computed before overwrite only if we saved it
            # separately; keep a copy above instead.
            counter_equal = all(no_db.get(k) == fresh.get(k) for k in KEYS)
            # both proofs came from same pvr path; check fresh proof accepted
            verdict = check(pvr)
            row = {
                "fen": fen,
                "no_db": {k: no_db.get(k) for k in KEYS} | {
                    "wall_s": round(no_db["wall_s"], 4),
                    "proof_sha256": no_db_sha},
                "fresh_db": {k: fresh.get(k) for k in KEYS} | {
                    "wall_s": round(fresh["wall_s"], 4),
                    "proof_sha256": sha256(pvr),
                    "db": fresh.get("db")},
                "counters_equal": counter_equal,
                "proof_bytes_equal": no_db_sha == sha256(pvr),
                "stats": stats_row,
                "verify": verify_row,
                "check": verdict,
            }
            result["cells"][cid] = row
            ok = (counter_equal and row["proof_bytes_equal"]
                  and fresh.get("db", {}).get("entries_added", 0) > 0
                  and verify_row.get("ok") is True
                  and all(v.get("valid") is True for v in verdict.values()))
            failed = failed or not ok
            print(cid, "ok" if ok else "FAIL",
                  "counters", counter_equal,
                  "bytes", row["proof_bytes_equal"],
                  "added", fresh.get("db", {}).get("entries_added"),
                  "wall_nodb", row["no_db"]["wall_s"],
                  "wall_db", row["fresh_db"]["wall_s"], flush=True)
    Path(HERE / "fresh-db.json").write_text(json.dumps(result, indent=2) + "\n")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
