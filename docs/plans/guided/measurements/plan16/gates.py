#!/usr/bin/env python3
"""Plan 16 gates 2 and 3: the memo moves no tree or proof byte.

Gate 2: the candidate binary with `--memo 1` against `--memo 32` on the five
gate cells, at the deterministic cap (`--seconds 60 --evals 200000`, no mate)
and at 10 s with a proof. Gate 3: `--guide hand` on the three guard cells,
baseline (`git archive HEAD`) against the candidate, at a deterministic
completing cap with a proof. Equal counters, `child_evals`, mate and `.pvr`
sha256. Writes `gate2.json` and `gate3.json` beside this file.
"""

import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORK = Path("/tmp/470M1-plan16")
BASE = WORK / "plain/target/release/470MI"
CAND = WORK / "candidate/target/release/470MI"
GUARD = Path("/workspace/470M1/bench/sets/guard.json")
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


def run(binary: Path, fen: str, *, memo: int | None, guide: str | None,
        seconds: int, evals: int | None, proofs: Path | None) -> dict:
    command = [str(binary), "prove", fen, "--seconds", str(seconds),
               "--memory", "192", "--json"]
    if memo is not None:
        command += ["--memo", str(memo)]
    if guide is not None:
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
            "a": {key: a.get(key) for key in keys},
            "b": {key: b.get(key) for key in keys}}


def gate2() -> dict:
    five = cells("cells-five.json")
    cases = []
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        for cid, fen in five.items():
            a = run(CAND, fen, memo=1, guide=None, seconds=60, evals=200_000,
                    proofs=None)
            b = run(CAND, fen, memo=32, guide=None, seconds=60, evals=200_000,
                    proofs=None)
            cases.append(compare(f"{cid} memo 1 vs 32 @ 60s/200k", a, b, False))
        for cid, fen in five.items():
            a = run(CAND, fen, memo=1, guide=None, seconds=10, evals=None,
                    proofs=tmp / f"{cid}-m1.pvr")
            b = run(CAND, fen, memo=32, guide=None, seconds=10, evals=None,
                    proofs=tmp / f"{cid}-m32.pvr")
            cases.append(compare(f"{cid} memo 1 vs 32 @ 10s", a, b, True))
    failed = [case for case in cases if not case["equal"]]
    return {"cases": cases, "failed": failed, "passed": not failed}


def gate3() -> dict:
    guard = {c["id"]: c["fen"] for c in json.loads(GUARD.read_text())["cells"]}
    cases = []
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        for cid, fen in guard.items():
            a = run(BASE, fen, memo=None, guide="hand", seconds=60,
                    evals=100_000_000, proofs=tmp / f"{cid}-base.pvr")
            b = run(CAND, fen, memo=None, guide="hand", seconds=60,
                    evals=100_000_000, proofs=tmp / f"{cid}-cand.pvr")
            cases.append(compare(f"{cid} hand @ 60s/100M", a, b, True))
    failed = [case for case in cases if not case["equal"]]
    return {"cases": cases, "failed": failed, "passed": not failed}


def main() -> None:
    for name, result in (("gate2", gate2()), ("gate3", gate3())):
        (HERE / f"{name}.json").write_text(json.dumps(result, indent=2) + "\n")
        print(name, json.dumps({"cases": len(result["cases"]),
                                "failed": len(result["failed"]),
                                "passed": result["passed"]}))


if __name__ == "__main__":
    main()
