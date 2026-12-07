#!/usr/bin/env python3
"""Plan 20 gates 3 and 4: the mapped allocation does not move the tree.

Determinism: three repeats of model `core`, model `18985` and hand `core`, with
`-v` and a proof, then once plain; every counter and every proof byte must
repeat, and base and prototype must agree.

Tree identity: every search plan 19 completed (goal strong/held-out, matched
strong, guard) must give the same `nodes`, `child_evals` and `mate` as
plan19's `gate4.json`.
"""
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
PLAN19 = HERE.parent / "plan19"
BASE = Path("/tmp/470M1-plan20/bin/base")
PROTO = Path("/tmp/470M1-plan20/bin/proto2")
SETS = Path("/workspace/470M1/bench/sets")
CELLS = {
    "core": "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
    "18985": "rnbqk1nr/p2pp2p/2p3p1/1p2Pp2/3P4/2NB4/PPP2PPP/R1BQK2R w KQkq - 0 1",
}
KEYS = ("found", "mate", "nodes", "child_evals", "expansions", "seed", "memo_mb")


def run(binary: Path, fen: str, guide: str | None, proof: Path | None,
        verbose: bool, seconds: float = 10) -> dict:
    cmd = ["taskset", "-c", "1", str(binary), "prove", fen,
           "--seconds", str(seconds), "--memory", "192", "--json"]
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
    counters["returncode"] = done.returncode
    if proof and proof.is_file():
        counters["proof_sha256"] = hashlib.sha256(proof.read_bytes()).hexdigest()
    return counters


def group(binary: Path, name: str, guide: str | None) -> dict:
    fen = CELLS[name]
    with tempfile.TemporaryDirectory() as tmp:
        runs = [run(binary, fen, guide, Path(tmp) / f"{name}-{i}.pvr", True)
                for i in range(3)]
    plain = run(binary, fen, guide, None, False)
    return {
        "runs": runs,
        "identical": all(all(r[k] == runs[0][k] for k in KEYS) for r in runs),
        "proof_bytes_identical": len({r.get("proof_sha256") for r in runs}) == 1
        and runs[0].get("proof_sha256") is not None,
        "logging_and_proofs_do_not_move": all(plain[k] == runs[0][k] for k in KEYS),
        "plain_run": plain,
    }


determinism = {}
for name in CELLS:
    for guide in (None, "hand"):
        label = f"{guide or 'model'}-{name}"
        base = group(BASE, name, guide)
        proto = group(PROTO, name, guide)
        determinism[label] = {
            "guide": guide or "default",
            "base": base,
            "proto": proto,
            "same_as_base": all(
                base["runs"][0][k] == proto["runs"][0][k] for k in KEYS)
            and base["runs"][0].get("proof_sha256")
            == proto["runs"][0].get("proof_sha256"),
        }
        print(f"determinism {label}: identical={proto['identical']} "
              f"bytes={proto['proof_bytes_identical']} same_as_base="
              f"{determinism[label]['same_as_base']}", flush=True)

(HERE / "determinism.json").write_text(json.dumps(determinism, indent=2) + "\n")

plan19 = json.loads((PLAN19 / "gate4.json").read_text())
fen = {}
for set_name in ("goal-v1", "matched-v1", "guard"):
    for cell in json.loads((SETS / f"{set_name}.json").read_text())["cells"]:
        fen[cell["id"]] = cell["fen"]

gate4 = {}
for column in ("goal-strong", "goal-held-out", "matched-strong", "guard"):
    guide = "hand" if column == "guard" else None
    rows = {}
    for cell_id, expected in plan19[column]["cells"].items():
        got = run(PROTO, fen[cell_id], guide, None, False)
        want = expected["got"]
        rows[cell_id] = {
            "got": {k: got.get(k) for k in ("mate", "nodes", "child_evals")},
            "plan19": want,
            "match": all(got.get(k) == want.get(k)
                         for k in ("mate", "nodes", "child_evals")),
        }
        print(f"gate4 {column} {cell_id}: {rows[cell_id]['match']}", flush=True)
    gate4[column] = {
        "completed": len(rows),
        "mismatches": [c for c, r in rows.items() if not r["match"]],
        "cells": rows,
    }

(HERE / "gate4.json").write_text(json.dumps(gate4, indent=2) + "\n")
print(json.dumps({k: {kk: vv for kk, vv in v.items() if kk != "cells"}
                  for k, v in gate4.items()}, indent=2))
