#!/usr/bin/env python3
"""Plan 8 gates 1-2: proof bytes and both checkers on the A/B and guard cells.

One-off; no standing tool covers a two-binary, multi-cell proof equality. The
baseline (committed stale profile) and candidate (refreshed profile) binaries
are run in one session; their counters are compared, the `.pvr` bytes are
compared, and every proof is checked by `470MI check` and the pinned provari.
"""
from __future__ import annotations

import hashlib
import json
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "bench")
import runs  # noqa: E402

LONG = ["1051b3d28a27", "18985b7b1ff9", "1afa6ba696a7", "61e7a0c5244b",
        "69b38a99ef0a", "889610a7f3d7", "8ac94bdaadd9", "b9a7ed7eb368",
        "c2bf494a61e0", "db6a741c723f", "dd3f89766a40", "dfc0cc9f9cf8"]
SHORT = ["4445f150cfad", "4610032faa96", "ae8763570b09", "c5809c3fdba1"]
GUARD = ["core", "1eb80b92f92c", "db6a741c723f"]
SIDES = {
    "base": "/tmp/470M1-bins/plan8-base/470MI",
    "cand": "/tmp/470M1-bins/plan8-cand/470MI",
}
CHECKER = "/tmp/470M1-bins/plan8-cand/470MI"
PROVARI = "/tmp/470M1-oracle/provari/target/release/provari"
OUT = Path("/tmp/470M1-plan8-proofs")
KEYS = ("found", "mate", "nodes", "child_evals", "expansions")


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    out = {"cells": {}}
    for band, cells, args in (("long", LONG, []), ("short", SHORT, []),
                              ("guard", GUARD, ["--guide", "hand"])):
        for cid in cells:
            fen = runs.cells(cid)[0]["fen"]
            rec = {"fen": fen, "band": band}
            for side, binary in SIDES.items():
                d = OUT / side
                d.mkdir(parents=True, exist_ok=True)
                proof = d / f"{cid}.pvr"
                done = subprocess.run(
                    [binary, "prove", fen, "--seconds", "10", "--memory", "192",
                     "--json", "--threads", "1", "--proofs", str(proof), *args],
                    capture_output=True, text=True)
                row = json.loads(done.stdout.strip().splitlines()[-1])
                rec[side] = {k: row.get(k) for k in KEYS}
                rec[side]["returncode"] = done.returncode
                rec[side]["proof_sha256"] = sha(proof)
                rec[side]["proof"] = str(proof)
                ours = subprocess.run(
                    [CHECKER, "check", str(proof)],
                    capture_output=True, text=True)
                theirs = subprocess.run(
                    [PROVARI, "check", str(proof)],
                    capture_output=True, text=True)
                rec[side]["ours_valid"] = json.loads(
                    ours.stdout.strip().splitlines()[-1])["valid"]
                rec[side]["provari_valid"] = json.loads(
                    theirs.stdout.strip().splitlines()[-1])["valid"]
            rec["counters_equal"] = all(
                rec["base"][k] == rec["cand"][k] for k in KEYS)
            rec["bytes_equal"] = (rec["base"]["proof_sha256"]
                                  == rec["cand"]["proof_sha256"])
            rec["accepted"] = all(
                rec[s][k] for s in SIDES
                for k in ("ours_valid", "provari_valid"))
            out["cells"][cid] = rec
    out["all_counters_equal"] = all(
        c["counters_equal"] for c in out["cells"].values())
    out["all_bytes_equal"] = all(c["bytes_equal"] for c in out["cells"].values())
    out["all_accepted"] = all(c["accepted"] for c in out["cells"].values())
    Path("docs/plans/speed/measurements/plan8/proofs.json").write_text(
        json.dumps(out, indent=2) + "\n")
    print(json.dumps({k: v for k, v in out.items() if k != "cells"}, indent=2))
    for cid, c in out["cells"].items():
        print(cid, "counters", c["counters_equal"], "bytes", c["bytes_equal"],
              "accepted", c["accepted"])
    return 0 if (out["all_counters_equal"] and out["all_bytes_equal"]
                 and out["all_accepted"]) else 1


if __name__ == "__main__":
    raise SystemExit(main())
