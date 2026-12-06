#!/usr/bin/env python3
"""Plan 15 gate 1: the NEON kernels move no counter, mate or proof byte.

Runs the baseline (`git archive HEAD`) and the candidate on the five gate
cells with the default guide, `--guide hand` and `--guide none`. A
deterministic `--evals` cap makes a no-win stop at the same counter on both
builds; a 10 s pass carries mate and `.pvr` sha256 where a mate is found.
Writes `gate1.json` beside this file.
"""

import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORK = Path("/tmp/470M1-plan15")
BASE = WORK / "plain/target/release/470MI"
CAND = WORK / "candidate/target/release/470MI"
FIELDS = ("found", "mate", "nodes", "child_evals", "expansions", "root")


def cells(name: str) -> dict[str, str]:
    data = json.loads((HERE / name).read_text())
    return {c["id"]: c["fen"] for c in data["cells"]}


def last_json(text: str) -> dict:
    for line in reversed(text.splitlines()):
        line = line.strip()
        if line.startswith("{"):
            return json.loads(line)
    raise RuntimeError("no JSON line")


def run(binary: Path, fen: str, *, guide: str, seconds: int,
        evals: int | None, proofs: Path | None) -> dict:
    command = [str(binary), "prove", fen, "--seconds", str(seconds),
               "--memory", "192", "--json"]
    if guide != "default":
        command += ["--guide", guide]
    if evals is not None:
        command += ["--evals", str(evals)]
    if proofs is not None:
        command += ["--proofs", str(proofs)]
    output = subprocess.run(command, capture_output=True, text=True, check=False)
    result = last_json(output.stdout)
    if proofs is not None and proofs.is_file():
        result["proof_sha256"] = hashlib.sha256(proofs.read_bytes()).hexdigest()
        proofs.unlink()
    return result


def compare(label: str, a: dict, b: dict, proof: bool) -> dict:
    keys = FIELDS + (("proof_sha256",) if proof else ())
    moved = {key: [a.get(key), b.get(key)] for key in keys
             if a.get(key) != b.get(key)}
    return {"case": label, "equal": not moved, "moved": moved,
            "baseline": {key: a.get(key) for key in keys},
            "candidate": {key: b.get(key) for key in keys}}


def main() -> None:
    five = cells("cells-five.json")
    cases = []
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        # Deterministic counters at the plan's cap: no mate, so no proof.
        for cid, fen in five.items():
            for guide in ("default", "hand", "none"):
                base = run(BASE, fen, guide=guide, seconds=60, evals=200_000,
                           proofs=None)
                cand = run(CAND, fen, guide=guide, seconds=60, evals=200_000,
                           proofs=None)
                cases.append(compare(
                    f"{cid} {guide} @ 60s/200k", base, cand, False))
        # The bench cells at 10 s (default) and at a deterministic
        # completing cap (hand, none), with the proof bytes.
        for cid, fen in five.items():
            for guide, seconds, evals in (("default", 10, None),
                                          ("hand", 60, 100_000_000),
                                          ("none", 60, 100_000_000)):
                base = run(BASE, fen, guide=guide, seconds=seconds, evals=evals,
                           proofs=tmp / f"{cid}-{guide}-base.pvr")
                cand = run(CAND, fen, guide=guide, seconds=seconds, evals=evals,
                           proofs=tmp / f"{cid}-{guide}-cand.pvr")
                cases.append(compare(
                    f"{cid} {guide} @ {seconds}s", base, cand, True))
    failed = [case for case in cases if not case["equal"]]
    result = {"cases": cases, "failed": failed, "passed": not failed,
              "note": "200k evals stops before any mate; the 10 s pass "
                      "carries mate and .pvr sha256 where a mate is found"}
    (HERE / "gate1.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"cases": len(cases), "failed": len(failed),
                      "passed": not failed}, indent=2))


if __name__ == "__main__":
    main()
