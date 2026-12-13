#!/usr/bin/env python3
"""Plan 3 gate 1: the layout's `.pvr` bytes and both checkers, baseline vs V4.

A one-off: no bench tool exports two binaries' proofs for byte comparison.
Runs the baseline and the V4 binary (committed profile) on two model cells and
one hand-guard cell, at CPU 4, and records digests and verdicts.
"""
import hashlib
import json
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "bench")
import runs

m = Path("docs/plans/speed/measurements/plan3")
out_dir = Path("/tmp/470M1-plan3-proofs")
out_dir.mkdir(parents=True, exist_ok=True)
provari = "/tmp/470M1-oracle/provari/target/release/provari"
cells = [
    (cid, []) for cid in (
        "1051b3d28a27", "18985b7b1ff9", "1afa6ba696a7", "61e7a0c5244b",
        "69b38a99ef0a", "889610a7f3d7", "8ac94bdaadd9", "b9a7ed7eb368",
        "c2bf494a61e0", "db6a741c723f", "dd3f89766a40", "dfc0cc9f9cf8",
        "4445f150cfad", "4610032faa96", "ae8763570b09", "c5809c3fdba1",
    )
] + [(cid, ["--guide", "hand"])
     for cid in ("1eb80b92f92c", "core", "db6a741c723f")]
sides = {
    "base": "target/release/470MI",
    "v4": "/tmp/470M1-bins/plan3-cand-oldpgo/470MI",
}
out = {"cells": {}}
ok = True
for cid, extra in cells:
    fen = runs.cells(cid)[0]["fen"]
    label = cid + ("-hand" if extra else "")
    rec = {}
    for side, binary in sides.items():
        path = out_dir / f"{side}-{label}.pvr"
        path.unlink(missing_ok=True)
        argv = ["taskset", "-c", "4", binary, "prove", fen, "--seconds", "10",
                "--memory", "192", "--json", "--threads", "1",
                "--proofs", str(path), *extra]
        done = subprocess.run(argv, capture_output=True, text=True)
        row = json.loads(done.stdout.strip().splitlines()[-1])
        ours = subprocess.run(["target/release/470MI", "check", str(path)],
                              capture_output=True, text=True)
        theirs = subprocess.run([provari, "check", str(path)],
                                capture_output=True, text=True)
        rec[side] = {
            "found": row.get("found"), "mate": row.get("mate"),
            "nodes": row.get("nodes"), "child_evals": row.get("child_evals"),
            "expansions": row.get("expansions"),
            "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
            "ours": json.loads(ours.stdout)["valid"],
            "theirs": json.loads(theirs.stdout)["valid"],
        }
    rec["bytes_equal"] = rec["base"]["sha256"] == rec["v4"]["sha256"]
    rec["counters_equal"] = all(rec["base"][k] == rec["v4"][k] for k in
                                ("found", "mate", "nodes", "child_evals",
                                 "expansions"))
    rec["accepted"] = all(rec[s]["ours"] and rec[s]["theirs"]
                          for s in sides)
    ok &= rec["bytes_equal"] and rec["counters_equal"] and rec["accepted"]
    out["cells"][label] = rec
(m / "proofs.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps(out, indent=2))
sys.exit(0 if ok else 1)
