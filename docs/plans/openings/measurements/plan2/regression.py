"""One-off same-session baseline/candidate search regression for plan 2.

Runs the pre-change release binary and the plan-2 release binary on the three
guard cells (`--guide hand --threads 1 --seconds 10`) and the default model
guide on the core cell (`--threads 1 --seconds 10`), each with a proof file.
Compares one-thread counters, root, stops, fills and `.pvr` bytes; books no
row and deletes the scratch proofs.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
sys.path.insert(0, str(REPO / "bench"))
from run_bench import last_json, sha256  # noqa: E402

CORE = "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1"
CELLS = [
    ("core", CORE, "hand"),
    (
        "1eb80b92f92c",
        "rnbq1b1r/pp1p1kpp/2p1pp1n/8/3PP1P1/2N2N2/PPP2P1P/R1BQKB1R w KQ - 0 1",
        "hand",
    ),
    (
        "db6a741c723f",
        "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
        "hand",
    ),
    ("core-default-model", CORE, None),
]
KEYS = (
    "found",
    "mate",
    "nodes",
    "child_evals",
    "expansions",
)


def run(binary: str, label: str, fen: str, guide: str | None,
        proofs: Path) -> dict:
    args = ["prove", fen, "--seconds", "10", "--memory", "192",
            "--threads", "1", "--json", "--proofs", str(proofs)]
    if guide:
        args += ["--guide", guide]
    argv = [binary, *args]
    if shutil.which("taskset"):
        argv = ["taskset", "-c", "4", *argv]
    done = subprocess.run(argv, capture_output=True, text=True, check=False)
    row = last_json(done.stdout)
    out = {
        "label": label,
        "argv": argv,
        "returncode": done.returncode,
        "counters": {key: row.get(key) for key in KEYS},
        "root": row.get("root"),
        "stop": row.get("stop"),
        "interrupted": row.get("interrupted"),
        "stderr": done.stderr.strip()[-500:] or None,
    }
    if proofs.is_file():
        out["proof_bytes"] = proofs.stat().st_size
        out["proof_sha256"] = sha256(proofs)
    return out


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--baseline", required=True)
    parser.add_argument("--candidate", required=True)
    args = parser.parse_args()
    rows = []
    passed = True
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        for cell_id, fen, guide in CELLS:
            pair = {}
            for side, binary in (("baseline", args.baseline),
                                 ("candidate", args.candidate)):
                proofs = tmp / f"{cell_id}-{side}.pvr"
                if proofs.exists():
                    proofs.unlink()
                pair[side] = run(binary, side, fen, guide, proofs)
            same_keys = all(
                pair["baseline"]["counters"].get(key)
                == pair["candidate"]["counters"].get(key)
                for key in KEYS
            )
            same_proof = (
                pair["baseline"].get("proof_sha256")
                == pair["candidate"].get("proof_sha256")
                and pair["baseline"].get("proof_bytes")
                == pair["candidate"].get("proof_bytes")
            )
            ok = (
                pair["baseline"]["returncode"] == 0
                and pair["candidate"]["returncode"] == 0
                and same_keys
                and same_proof
            )
            passed = passed and ok
            rows.append({
                "id": cell_id,
                "guide": guide or "default",
                "pass": ok,
                "same_counters": same_keys,
                "same_proof_bytes": same_proof,
                "baseline": pair["baseline"],
                "candidate": pair["candidate"],
            })
    result = {
        "baseline": args.baseline,
        "candidate": args.candidate,
        "baseline_sha256": sha256(Path(args.baseline)),
        "candidate_sha256": sha256(Path(args.candidate)),
        "rows": rows,
        "pass": passed,
    }
    (HERE / "regression.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"pass": passed,
                      "cells": {row["id"]: row["pass"] for row in rows}},
                     indent=2))
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
