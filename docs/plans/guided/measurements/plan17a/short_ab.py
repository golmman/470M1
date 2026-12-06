#!/usr/bin/env python3
"""Profile the 144 MB table's short-search cost: base 128 / cand 144,
15 interleaved repeats of the five strong cells under 0.2 s, plus an
allocation-only probe (`--evals 1`) on `4445`. Writes `short_ab.json`."""

import json
import statistics
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = "/tmp/470M1-plan17/baseline/target/release/470MI"
CAND = "/tmp/470M1-plan17/candidate/target/release/470MI"
CELLS = {
    "1eb80b92f92c": "rnbq1b1r/pp1p1kpp/2p1pp1n/8/3PP1P1/2N2N2/PPP2P1P/R1BQKB1R w KQ - 0 1",
    "4445f150cfad": "rnbq1bnr/pp1ppkpp/2p2p2/1N6/8/5N2/PPPPPPPP/R1BQKB1R w KQ - 0 1",
    "9a8566095b1f": "rnbqkb1r/pp1pp1pp/5p1n/2p5/3P2P1/2N2N2/PPP1PP1P/R1BQKB1R w KQkq - 0 1",
    "ae8763570b09": "rnbqkbnr/pp2p1p1/2pp1p1p/6N1/4P3/2N5/PPPP1PPP/R1BQKB1R w KQkq - 0 1",
    "c5809c3fdba1": "rnb1kb1r/pp1p3p/2p1ppp1/3P4/4PB2/8/PPP2P1P/R2QKB1R w KQkq - 0 1",
}


def run(binary, fen, evals=None):
    command = ["taskset", "-c", "4", binary, "prove", fen,
               "--seconds", "10", "--memory", "192", "--json"]
    if evals is not None:
        command += ["--evals", str(evals)]
    proc = subprocess.run(command, capture_output=True, text=True)
    line = [l for l in proc.stdout.splitlines() if l.startswith("{")][-1]
    return json.loads(line)


def main() -> None:
    result = {"full": {}, "alloc": {}}
    for cid, fen in CELLS.items():
        result["full"][cid] = {"base": [], "cand": []}
        for repeat in range(1, 16):
            for side, binary in (("base", BASE), ("cand", CAND)):
                one = run(binary, fen)
                result["full"][cid][side].append({
                    "ms": one["ms"], "nodes": one.get("nodes"),
                    "child_evals": one.get("child_evals"),
                })
    fen = CELLS["4445f150cfad"]
    result["alloc"]["4445f150cfad"] = {"base": [], "cand": []}
    for repeat in range(1, 21):
        for side, binary in (("base", BASE), ("cand", CAND)):
            one = run(binary, fen, evals=1)
            result["alloc"]["4445f150cfad"][side].append({"ms": one["ms"]})
    for cid, sides in result["full"].items():
        print(cid, {side: statistics.median(x["ms"] for x in xs)
                    for side, xs in sides.items()})
    print("alloc", {side: statistics.median(x["ms"] for x in xs)
                    for side, xs in result["alloc"]["4445f150cfad"].items()})
    (HERE / "short_ab.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
