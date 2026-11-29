#!/usr/bin/env python3
"""Plan 6 per-step instrument: guard counters, proof bytes and `core` `Ir`.

Each plan-6 step (2-7) ends with `cargo test`, the three guard cells at the
canonical cap, and one cachegrind `Ir` reading of `core` against the step-1
baseline. This script runs exactly that for one binary and writes
`<step>.json` beside itself:

- the three guard cells with `--seconds 10 --memory 192 --guide hand
  --seed 0 --json --proofs /tmp/...`, recording the counters and the sha256
  of the `.pvr` (compared with plan 5's candidate proofs);
- one `valgrind --tool=cachegrind --cache-sim=no` run of `core` with no
  `--seconds`, so the whole search is counted, recording `Ir`.

Raw cachegrind files stay under /tmp; nothing else is kept there.

    measure.py <step> <binary>
"""
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
RAW = Path("/tmp/470M1-plan6-cachegrind")
PLAN5 = HERE.parent / "plan5" / "guard" / "proofs" / "candidate"
COUNTERS = ("found", "mate", "nodes", "child_evals", "expansions")
CELLS = json.loads((HERE.parents[4] / "bench" / "sets" / "guard.json").read_text())["cells"]


def last_json(text: str) -> dict:
    for line in reversed(text.splitlines()):
        try:
            return json.loads(line)
        except json.JSONDecodeError:
            continue
    return {}


def prove(binary: str, fen: str, cap: bool = True) -> list[str]:
    command = [binary, "prove", fen, "--memory", "192",
               "--guide", "hand", "--seed", "0", "--json"]
    return command + (["--seconds", "10"] if cap else [])


def guard(binary: str, step: str) -> list[dict]:
    runs = []
    for cell in CELLS:
        proof = RAW / f"{step}-{cell['id']}.pvr"
        proof.parent.mkdir(parents=True, exist_ok=True)
        proc = subprocess.run(prove(binary, cell["fen"]) + ["--proofs", str(proof)],
                              capture_output=True, text=True, check=True)
        payload = last_json(proc.stdout)
        recorded = dict(zip(COUNTERS, (payload.get(key) for key in COUNTERS)))
        digest = hashlib.sha256(proof.read_bytes()).hexdigest() if proof.exists() else None
        reference = PLAN5 / f"{cell['id']}.pvr"
        runs.append({
            "cell": cell["id"], **recorded,
            "ms": payload.get("ms"),
            "proof_sha256": digest,
            "proof_matches_plan5": digest is not None
            and digest == hashlib.sha256(reference.read_bytes()).hexdigest(),
        })
    return runs


def cachegrind(step: str, binary: str) -> dict:
    out = RAW / f"{step}-core.out"
    cell = next(cell for cell in CELLS if cell["id"] == "core")
    proc = subprocess.run(
        ["valgrind", "--tool=cachegrind", "--cache-sim=no",
         f"--cachegrind-out-file={out}", *prove(binary, cell["fen"], cap=False)],
        capture_output=True, text=True, check=True)
    refs = re.search(r"I\s+refs:\s+([\d,]+)", proc.stderr)
    if refs is None:
        sys.exit(f"no I refs:\n{proc.stderr}")
    payload = last_json(proc.stdout)
    return {
        "Ir": int(refs.group(1).replace(",", "")),
        **{key: payload.get(key) for key in COUNTERS},
    }


def main() -> None:
    step, binary = sys.argv[1], sys.argv[2]
    RAW.mkdir(parents=True, exist_ok=True)
    ir = cachegrind(step, binary)
    runs = guard(binary, step)
    if step == "step1":
        result = {"step": step, "binary": binary,
                  "cachegrind": {**ir, "base_Ir": ir["Ir"], "delta": 0.0},
                  "guard": runs}
    else:
        base = json.loads((HERE / "step1.json").read_text())
        expected = {run["cell"]: dict(zip(COUNTERS, (run[key] for key in COUNTERS)))
                    for run in base["guard"]}
        result = {
            "step": step,
            "binary": binary,
            "cachegrind": {**ir, "base_Ir": base["cachegrind"]["Ir"],
                           "delta": ir["Ir"] / base["cachegrind"]["Ir"] - 1},
            "guard": runs,
            "counters_match_step1": all(
                dict(zip(COUNTERS, (run[key] for key in COUNTERS))) == expected[run["cell"]]
                for run in runs),
            "proofs_match_plan5": all(run["proof_matches_plan5"] for run in runs),
        }
    (HERE / f"{step}.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"step": step, "delta": result["cachegrind"]["delta"],
                      "counters": result.get("counters_match_step1"),
                      "proofs": result.get("proofs_match_plan5")}))


if __name__ == "__main__":
    main()
