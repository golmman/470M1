#!/usr/bin/env python3
"""Gate 1 for plan 13: the arms must not move the tree or the proof bytes.

Runs the baseline and the candidate binary on the four measured cells plus
`easy-win`, with the default guide, `--guide hand` and `--guide none`, and
compares the counters, `child_evals`, mate and the `.pvr` sha256. A mismatch
is a veto and the arm reverts.
"""

import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = Path("/tmp/470M1-plan13/plain/target/release/470MI")
CAND = Path("/tmp/470M1-plan13/r2/target/release/470MI")
CELLS = {
    "18985b7b1ff9": "rnbqk1nr/p2pp2p/2p3p1/1p2Pp2/3P4/2NB4/PPP2PPP/R1BQK2R w KQkq - 0 1",
    "1afa6ba696a7": "rnbqkb1r/pppp2pp/5n2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
    "db6a741c723f": "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
    "core": "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
    "easy-win": "rnbq1b1r/pp1p1kpp/2p1pp1n/8/3PP1P1/2N2N2/PPP2P1P/R1BQKB1R w KQ - 0 1",
}
GUIDES = (None, "hand", "none")


def run(binary, fen, guide, proof):
    # A deterministic child-eval cap above every run that proves (84.8M the
    # longest) makes the no-win configs stop at the same counter on both
    # builds, where a 10 s wall stop would let timing decide. The 60 s wall
    # is a backstop only.
    argv = [str(binary), "prove", fen, "--seconds", "60", "--memory",
            "192", "--evals", "100000000", "--json", "--proofs", str(proof)]
    if guide:
        argv += ["--guide", guide]
    out = subprocess.run(argv, capture_output=True, text=True, check=False)
    payload = {}
    for line in reversed(out.stdout.splitlines()):
        if line.strip().startswith("{"):
            payload = json.loads(line)
            break
    sha = None
    if proof.is_file():
        sha = hashlib.sha256(proof.read_bytes()).hexdigest()
    return {
        "returncode": out.returncode,
        "found": payload.get("found"),
        "mate": payload.get("mate"),
        "nodes": payload.get("nodes"),
        "child_evals": payload.get("child_evals"),
        "expansions": payload.get("expansions"),
        "proof_sha256": sha,
    }


def main():
    result = {"baseline": str(BASE), "candidate": str(CAND), "cells": {},
              "ok": True}
    with tempfile.TemporaryDirectory() as tmp:
        for cell, fen in CELLS.items():
            entry = {}
            for guide in GUIDES:
                name = guide or "default"
                readings = {}
                for side, binary in (("base", BASE), ("cand", CAND)):
                    proof = Path(tmp) / f"{cell}-{name}-{side}.pvr"
                    readings[side] = run(binary, fen, guide, proof)
                keys = ("returncode", "found", "mate", "nodes", "child_evals",
                        "expansions", "proof_sha256")
                same = all(readings["base"][k] == readings["cand"][k]
                           for k in keys)
                entry[name] = {"same": same, "readings": readings}
                if not same:
                    result["ok"] = False
            result["cells"][cell] = entry
            print(cell, {name: entry[name]["same"] for name in entry},
                  flush=True)
    (HERE / "gate1.json").write_text(json.dumps(result, indent=1) + "\n")
    print("gate 1:", "pass" if result["ok"] else "FAIL")
    sys.exit(0 if result["ok"] else 1)


if __name__ == "__main__":
    main()
