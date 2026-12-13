#!/usr/bin/env python3
"""Plan 5 gates 1-2: proof bytes and both checkers on the three probe cells.

One-off; no standing tool covers a two-binary, three-cell proof equality. The
release binary and the debug-info probe binary are run in one session; their
counters are compared, the `.pvr` bytes are compared, and every proof is
checked by `470MI check` and the pinned provari.
"""
from __future__ import annotations

import hashlib
import json
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "bench")
import runs  # noqa: E402

CELLS = ["dfc0cc9f9cf8", "1051b3d28a27", "db6a741c723f"]
SIDES = {
    "release": "target/release/470MI",
    "probe": "/tmp/470M1-bins/plan5-probe/470MI",
}
PROVARI = "/tmp/470M1-oracle/provari/target/release/provari"
OUT = Path("/tmp/470M1-plan5-proofs")
KEYS = ("found", "mate", "nodes", "child_evals", "expansions")


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    out = {"cells": {}}
    for cid in CELLS:
        fen = runs.cells(cid)[0]["fen"]
        rec = {"fen": fen}
        for side, binary in SIDES.items():
            d = OUT / side
            d.mkdir(parents=True, exist_ok=True)
            proof = d / f"{cid}.pvr"
            done = subprocess.run(
                [binary, "prove", fen, "--seconds", "10", "--memory", "192",
                 "--json", "--threads", "1", "--proofs", str(proof)],
                capture_output=True, text=True)
            row = json.loads(done.stdout.strip().splitlines()[-1])
            rec[side] = {k: row.get(k) for k in KEYS}
            rec[side]["returncode"] = done.returncode
            rec[side]["proof_sha256"] = sha(proof)
            rec[side]["proof"] = str(proof)
            ours = subprocess.run(
                ["target/release/470MI", "check", str(proof)],
                capture_output=True, text=True)
            theirs = subprocess.run(
                [PROVARI, "check", str(proof)],
                capture_output=True, text=True)
            rec[side]["ours_valid"] = json.loads(
                ours.stdout.strip().splitlines()[-1])["valid"]
            rec[side]["provari_valid"] = json.loads(
                theirs.stdout.strip().splitlines()[-1])["valid"]
        rec["counters_equal"] = all(
            rec["release"][k] == rec["probe"][k] for k in KEYS)
        rec["bytes_equal"] = (rec["release"]["proof_sha256"]
                              == rec["probe"]["proof_sha256"])
        rec["accepted"] = all(
            rec[s][k] for s in SIDES for k in ("ours_valid", "provari_valid"))
        out["cells"][cid] = rec
    out["all_counters_equal"] = all(
        c["counters_equal"] for c in out["cells"].values())
    out["all_bytes_equal"] = all(c["bytes_equal"] for c in out["cells"].values())
    out["all_accepted"] = all(c["accepted"] for c in out["cells"].values())
    Path("docs/plans/speed/measurements/plan5/proofs.json").write_text(
        json.dumps(out, indent=2) + "\n")
    print(json.dumps({k: v for k, v in out.items() if k != "cells"}, indent=2))
    for cid, c in out["cells"].items():
        print(cid, "counters", c["counters_equal"], "bytes", c["bytes_equal"],
              "accepted", c["accepted"])
    return 0 if (out["all_counters_equal"] and out["all_bytes_equal"]
                 and out["all_accepted"]) else 1


if __name__ == "__main__":
    raise SystemExit(main())
