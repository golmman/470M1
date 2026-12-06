#!/usr/bin/env python3
"""Page faults and instructions for the 4445 short cell, both binaries,
5 runs each, pinned CPU 4. Writes `perf.json`."""

import json
import statistics
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
BINS = {
    "base": "/tmp/470M1-plan17/baseline/target/release/470MI",
    "cand": "/tmp/470M1-plan17/candidate/target/release/470MI",
}
FEN = "rnbq1bnr/pp1ppkpp/2p2p2/1N6/8/5N2/PPPPPPPP/R1BQKB1R w KQ - 0 1"
EVENTS = ("page-faults", "minor-faults", "instructions", "cycles")
RUNS = 5


def main() -> None:
    result = {}
    for side, binary in BINS.items():
        runs = []
        for _ in range(RUNS):
            proc = subprocess.run(
                ["perf", "stat", "-x,", "-e", ",".join(EVENTS),
                 "taskset", "-c", "4", binary, "prove", FEN,
                 "--seconds", "10", "--memory", "192", "--json"],
                capture_output=True, text=True,
            )
            counts = {}
            for line in proc.stderr.splitlines():
                parts = line.split(",")
                if len(parts) < 3:
                    continue
                event = parts[2]
                key = None
                if event.startswith("page-faults"):
                    key = "page-faults"
                elif event.startswith("minor-faults"):
                    key = "minor-faults"
                elif "firestorm" in event and "instructions" in event:
                    key = "instructions"
                elif "firestorm" in event and "cycles" in event:
                    key = "cycles"
                if key is not None:
                    try:
                        counts[key] = int(parts[0])
                    except ValueError:
                        pass
            runs.append(counts)
        result[side] = {
            "runs": runs,
            "median": {key: statistics.median(r[key] for r in runs)
                       for key in EVENTS if all(key in r for r in runs)},
        }
        print(side, result[side]["median"])
    (HERE / "perf.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
