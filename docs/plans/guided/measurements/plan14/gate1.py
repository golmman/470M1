#!/usr/bin/env python3
"""Plan 14 gate 1: the memo moves no counter, mate or proof byte.

Runs the baseline (`git archive HEAD`) and the candidate with `--memo 0`,
`--memo 32` and the automatic size. A deterministic `--evals` cap makes a
no-win stop at the same counter on both builds; a second, completing cap
gives the proof bytes. Writes `gate1.json` beside this file.
"""

import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORK = Path("/tmp/470M1-plan14")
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


def run(binary: Path, fen: str, *, guide: str = "model", grade: bool = False,
        memo: int | None = None, seconds: int = 10, evals: int | None = None,
        proofs: Path | None = None) -> dict:
    command = [str(binary), "prove", fen, "--seconds", str(seconds),
               "--memory", "192", "--guide", guide, "--json"]
    if grade:
        command.append("--grade")
    if evals is not None:
        command += ["--evals", str(evals)]
    if memo is not None:
        command += ["--memo", str(memo)]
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
    four = cells("cells-four.json")
    five = cells("cells-five.json")
    cases = []
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        # Deterministic counters at the plan's cap, then the completing tree
        # and proof bytes (200k evals does not reach a mate on these cells).
        for cid in ("core", "db6a741c723f", "18985b7b1ff9"):
            for seconds, evals, proof in ((60, 200_000, False),
                                          (60, 100_000_000, True)):
                for memo in (0, 32):
                    base = run(BASE, four[cid], seconds=seconds, evals=evals,
                               proofs=tmp / f"{cid}-base-{memo}.pvr" if proof else None)
                    cand = run(CAND, four[cid], memo=memo, seconds=seconds,
                               evals=evals,
                               proofs=tmp / f"{cid}-cand-{memo}.pvr" if proof else None)
                    cases.append(compare(
                        f"{cid} memo 0 vs {memo} @ {seconds}s/{evals}",
                        base, cand, proof))
        # The bench cells at 10 s: defaults, hand, none and grad on core.
        for name, cellset, guide, grade, memo in (
            ("default", five, "model", False, None),
            ("hand", five, "hand", False, None),
            ("none", five, "none", False, None),
            ("grade", {"core": five["core"]}, "model", True, None),
        ):
            deterministic = guide in ("hand", "none", "model") and (
                guide != "model" or grade)
            seconds, evals = (60, 100_000_000) if deterministic else (10, None)
            for cid, fen in cellset.items():
                base = run(BASE, fen, guide=guide, grade=grade, seconds=seconds,
                           evals=evals,
                           proofs=tmp / f"{name}-{cid}-base.pvr")
                cand = run(CAND, fen, guide=guide, grade=grade, memo=memo,
                           seconds=seconds, evals=evals,
                           proofs=tmp / f"{name}-{cid}-cand.pvr")
                cases.append(compare(f"{name} {cid} @ {seconds}s", base, cand, True))
    failed = [case for case in cases if not case["equal"]]
    result = {"cases": cases, "failed": failed,
              "passed": not failed,
              "note": "200k evals stops before any mate; the second cap "
                      "carries mate and .pvr sha256"}
    (HERE / "gate1.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"cases": len(cases), "failed": len(failed),
                      "passed": not failed}, indent=2))


if __name__ == "__main__":
    main()
