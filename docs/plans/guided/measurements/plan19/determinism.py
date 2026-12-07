#!/usr/bin/env python3
"""Three-repeat determinism on the plan19 base binary (gate 4).

The learned guide (default) on `core` and `18985` with `-v` and a proof, then
once with neither; the hand guide on `core`. Every counter and every proof
byte must repeat, and the counters must equal plan 16's goal-strong / guard
reading for the same cell.
"""
import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

BIN = Path(sys.argv[1] if len(sys.argv) > 1 else "/tmp/470M1-plan19/bin/base")
CELLS = {
    "core": "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
    "18985": "rnbqk1nr/p2pp2p/2p3p1/1p2Pp2/3P4/2NB4/PPP2PPP/R1BQK2R w KQkq - 0 1",
}
MODEL = ["core", "18985"]
HAND = ["core"]
KEYS = ("found", "mate", "nodes", "child_evals", "expansions", "seed")
# plan 16's goal-strong (candidate, model, 192 MB, 128 MB table) and guard.
PLAN16 = {
    "model-core": {"mate": 15, "nodes": 304690, "child_evals": 3929183},
    "model-18985": {"mate": 28, "nodes": 1295847, "child_evals": 15660342},
    "hand-core": {"mate": 14, "nodes": 350430, "child_evals": 3896430},
}


def run(fen: str, guide: str | None, proof: Path | None, verbose: bool) -> dict:
    cmd = ["taskset", "-c", "1", str(BIN), "prove", fen,
           "--seconds", "10", "--memory", "192", "--json"]
    if guide:
        cmd += ["--guide", guide]
    if verbose:
        cmd.append("-v")
    if proof:
        cmd += ["--proofs", str(proof)]
    done = subprocess.run(cmd, capture_output=True, text=True, check=False)
    lines = [line for line in done.stdout.splitlines() if line.startswith("{")]
    row = json.loads(lines[-1]) if lines else {}
    counters = {key: row.get(key) for key in KEYS}
    counters["memo_mb"] = row.get("memo_mb")
    counters["returncode"] = done.returncode
    if proof and proof.is_file():
        counters["proof_sha256"] = hashlib.sha256(proof.read_bytes()).hexdigest()
    return counters


def group(name: str, guide: str | None) -> dict:
    fen = CELLS[name]
    with tempfile.TemporaryDirectory() as tmp:
        runs = [run(fen, guide, Path(tmp) / f"{name}-{i}.pvr", True)
                for i in range(3)]
    plain = run(fen, guide, None, False)
    identical = all(all(r[k] == runs[0][k] for k in KEYS) for r in runs)
    proofs = {r.get("proof_sha256") for r in runs}
    label = f"{guide or 'model'}-{name}"
    want = PLAN16[label]
    return {
        "guide": guide or "default",
        "runs": runs,
        "identical": identical,
        "proof_bytes_identical": len(proofs) == 1 and None not in proofs,
        "plain_run": plain,
        "logging_and_proofs_do_not_move": all(
            plain[k] == runs[0][k] for k in KEYS),
        "plan16": want,
        "matches_plan16": all(runs[0].get(k) == v for k, v in want.items()),
    }


out = {}
for name in MODEL:
    out[name] = group(name, None)
for name in HAND:
    out[f"hand-{name}"] = group(name, "hand")

path = Path(__file__).with_name("determinism.json")
path.write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps({name: {
    "identical": cell["identical"],
    "proof_bytes_identical": cell["proof_bytes_identical"],
    "logging_and_proofs_do_not_move": cell["logging_and_proofs_do_not_move"],
    "matches_plan16": cell["matches_plan16"],
} for name, cell in out.items()}, indent=2))
