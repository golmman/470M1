#!/usr/bin/env python3
"""Three-repeat determinism at the 144 MB table (plan18 gate 5).

The learned guide on `core` and `18985` with `-v` and a proof, then once with
neither; the hand guide on the three guard cells. Every counter and every
proof byte must repeat, so logging and proof collection do not move the tree.
"""
import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

BIN = Path(sys.argv[1] if len(sys.argv) > 1
           else "/tmp/470M1-plan18/candidate/target/release/470MI")
CELLS = {
    "core": "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
    "18985": "rnbqk1nr/p2pp2p/2p3p1/1p2Pp2/3P4/2NB4/PPP2PPP/R1BQK2R w KQkq - 0 1",
    "1eb": "rnbq1b1r/pp1p1kpp/2p1pp1n/8/3PP1P1/2N2N2/PPP2P1P/R1BQKB1R w KQ - 0 1",
    "db6a": "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
}
MODEL = ["core", "18985"]
HAND = ["core", "1eb", "db6a"]
KEYS = ("found", "mate", "nodes", "child_evals", "expansions", "seed")


def run(fen: str, guide: str | None, proof: Path | None, verbose: bool) -> dict:
    cmd = ["taskset", "-c", "4", str(BIN), "prove", fen,
           "--seconds", "10", "--memory", "192", "--json"]
    if guide:
        cmd += ["--guide", guide]
    if verbose:
        cmd.append("-v")
    if proof:
        cmd += ["--proofs", str(proof)]
    run = subprocess.run(cmd, capture_output=True, text=True, check=False)
    lines = [line for line in run.stdout.splitlines() if line.startswith("{")]
    row = json.loads(lines[-1]) if lines else {}
    counters = {key: row.get(key) for key in KEYS}
    counters["memo_mb"] = row.get("memo_mb")
    counters["returncode"] = run.returncode
    if proof and proof.is_file():
        counters["proof_sha256"] = hashlib.sha256(proof.read_bytes()).hexdigest()
    return counters


def group(name: str, guide: str | None) -> dict:
    fen = CELLS[name]
    with tempfile.TemporaryDirectory() as tmp:
        runs = [run(fen, guide, Path(tmp) / f"{name}-{i}.pvr", True)
                for i in range(3)]
    plain = run(fen, guide, None, False)
    keys = KEYS
    identical = all(all(r[k] == runs[0][k] for k in keys) for r in runs)
    proofs = {r.get("proof_sha256") for r in runs}
    return {
        "guide": guide or "default",
        "runs": runs,
        "identical": identical,
        "proof_bytes_identical": len(proofs) == 1 and None not in proofs,
        "plain_run": plain,
        "logging_and_proofs_do_not_move": all(
            plain[k] == runs[0][k] for k in keys),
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
} for name, cell in out.items()}, indent=2))
