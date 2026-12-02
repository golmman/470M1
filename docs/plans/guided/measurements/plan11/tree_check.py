#!/usr/bin/env python3
"""Gate 2 of `guided` plan 11: the kernels move no tree.

Runs the base and candidate binaries, one process at a time, on the three
guard cells and plan 10's four (five distinct cells), with the default guide
and with `--guide hand`, each writing its proof. The cap is long (120 s), so
every search ends by itself and its counters are deterministic at one thread.
Writes `tree-check.json` beside itself: per cell and guide, both sides'
nodes, child_evals, expansions, mate, proof moves and `.pvr` sha256, the
verdicts of `470MI check` and `provari check` on the candidate's proof, and
whether the two sides are equal. Proofs stay under `--work`.

Evidence helper, not a row: the bench driver remains the authority for rows.
"""

import argparse
import hashlib
import json
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROVARI = Path("/tmp/470M1-oracle/provari/target/release/provari")
BINARIES = {"base": Path("/tmp/470M1-plan11/base/470MI"),
            "cand": Path("/tmp/470M1-plan11/cand/470MI")}
CELLS = {
    "core": "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
    "1eb80b92f92c": "rnbq1b1r/pp1p1kpp/2p1pp1n/8/3PP1P1/2N2N2/PPP2P1P/R1BQKB1R w KQ - 0 1",
    "db6a741c723f": "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
    "18985b7b1ff9": "rnbqk1nr/p2pp2p/2p3p1/1p2Pp2/3P4/2NB4/PPP2PPP/R1BQK2R w KQkq - 0 1",
    "1afa6ba696a7": "rnbqkb1r/pppp2pp/5n2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
}
GUIDES = {"default": [], "hand": ["--guide", "hand"]}
KEYS = ("found", "nodes", "child_evals", "expansions", "mate", "proof_moves")


def last_json(text):
    for line in reversed(text.splitlines()):
        if line.strip().startswith("{"):
            return json.loads(line)
    return {}


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None


def run(side, cell, guide, work, seconds):
    proof = work / f"{cell}-{guide}-{side}.pvr"
    proof.unlink(missing_ok=True)
    argv = [str(BINARIES[side]), "prove", CELLS[cell], "--seconds", str(seconds),
            "--memory", "192", "--json", "-q", "--proofs", str(proof)] + GUIDES[guide]
    done = subprocess.run(argv, capture_output=True, text=True, check=False)
    payload = last_json(done.stdout)
    row = {key: payload.get(key) for key in KEYS}
    row.update({"ms": payload.get("ms"), "exit": done.returncode,
                "pvr_sha256": sha256(proof), "command": argv})
    if side == "cand" and proof.is_file():
        ours = subprocess.run([str(BINARIES["cand"]), "check", str(proof)],
                              capture_output=True, text=True, check=False)
        theirs = subprocess.run([str(PROVARI), "check", str(proof)],
                                capture_output=True, text=True, check=False)
        row["ours"] = last_json(ours.stdout + ours.stderr).get("valid")
        row["provari"] = last_json(theirs.stdout + theirs.stderr).get("valid")
    return row


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--work", default="/tmp/470M1-plan11/tree")
    parser.add_argument("--seconds", type=int, default=120)
    o = parser.parse_args()
    work = Path(o.work)
    work.mkdir(parents=True, exist_ok=True)
    rows = []
    for guide in GUIDES:
        for cell in CELLS:
            sides = {side: run(side, cell, guide, work, o.seconds)
                     for side in ("base", "cand")}
            equal = all(sides["base"][k] == sides["cand"][k] for k in KEYS) and \
                sides["base"]["pvr_sha256"] == sides["cand"]["pvr_sha256"]
            row = {"id": cell, "guide": guide, "equal": equal, **sides}
            print(f"{guide} {cell}: equal={equal} found={sides['cand']['found']} "
                  f"nodes {sides['base']['nodes']}/{sides['cand']['nodes']} "
                  f"mate {sides['base']['mate']}/{sides['cand']['mate']} "
                  f"checks {sides['cand'].get('ours')}/{sides['cand'].get('provari')}",
                  flush=True)
            rows.append(row)
    result = {
        "binaries": {side: {"path": str(p), "sha256": sha256(p)}
                     for side, p in BINARIES.items()},
        "provari_sha256": sha256(PROVARI),
        "seconds": o.seconds,
        "all_equal": all(r["equal"] for r in rows),
        "all_found": all(r[s]["found"] for r in rows for s in ("base", "cand")),
        "all_accepted": all(r["cand"].get("ours") is True and
                            r["cand"].get("provari") is True for r in rows),
        "rows": rows,
    }
    (HERE / "tree-check.json").write_text(json.dumps(result, indent=1) + "\n")
    print(f"all_equal={result['all_equal']} all_found={result['all_found']} "
          f"all_accepted={result['all_accepted']}")


if __name__ == "__main__":
    main()
