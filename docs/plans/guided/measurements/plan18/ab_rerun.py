#!/usr/bin/env python3
"""Re-run a set A/B with the exact plan17 baseline/candidate binaries.

Usage: ab_rerun.py --set bench/sets/goal-v1.json --guide model --repeats 5 \
    --out strong_5_runs.json [--env G8_TABLE_MB=128 G8_INDEX=flat]
The 144 MB candidate is the plan17 product build; the env overrides exist
only in the diagnostic build and are never a product path.
"""

import argparse
import json
import os
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = "/tmp/470M1-plan17/baseline/target/release/470MI"
CAND = "/tmp/470M1-plan17/candidate/target/release/470MI"


def run(binary: str, fen: str, guide: str, env: dict) -> dict:
    environment = os.environ.copy()
    environment.update(env)
    command = ["taskset", "-c", "4", binary, "prove", fen,
               "--seconds", "10", "--memory", "192", "--json"]
    if guide == "hand":
        command += ["--guide", "hand"]
    proc = subprocess.run(command, capture_output=True, text=True,
                          env=environment)
    line = [l for l in proc.stdout.splitlines() if l.startswith("{")][-1]
    return json.loads(line)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--set", required=True)
    parser.add_argument("--guide", default="model")
    parser.add_argument("--repeats", type=int, default=5)
    parser.add_argument("--out", required=True)
    parser.add_argument("--env", nargs="*", default=[])
    args = parser.parse_args()
    env = dict(item.split("=", 1) for item in args.env)
    cells = json.loads(Path(args.set).read_text())["cells"]
    rows = []
    for cell in cells:
        for repeat in range(1, args.repeats + 1):
            for side, binary in (("base", BASE), ("cand", CAND)):
                one = run(binary, cell["fen"], args.guide, env)
                rows.append({"id": cell["id"], "side": side,
                             "repeat": repeat, "ms": one["ms"],
                             "nodes": one.get("nodes"),
                             "child_evals": one.get("child_evals"),
                             "found": one.get("found"),
                             "mate": one.get("mate")})
                print(cell["id"], side, repeat, one["ms"], flush=True)
    Path(args.out).write_text(json.dumps(rows, indent=2) + "\n")


if __name__ == "__main__":
    main()
