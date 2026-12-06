#!/usr/bin/env python3
"""Sample the table+proofs VMA's huge-page coverage over independent runs.
The same plan17 binaries, the censored `1051` cell (long enough to read
`/proc/<pid>/smaps`), 3 s each. Writes `thp.json`."""

import json
import re
import statistics
import subprocess
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
BINS = {
    "base": "/tmp/470M1-plan17/baseline/target/release/470MI",
    "cand": "/tmp/470M1-plan17/candidate/target/release/470MI",
}
FEN = "rnbq1rk1/p2p2pp/2p1pp1n/1p6/3PP1PP/2NB4/PPP2P2/R1BQK2R w KQ - 0 1"
SAMPLES = 6


def big_vma(pid: int):
    text = Path(f"/proc/{pid}/smaps").read_text()
    best = None
    start = size = huge = 0
    for line in text.splitlines():
        header = re.match(r"^([0-9a-f]+)-([0-9a-f]+) ", line)
        if header:
            if size > 10000 and (best is None or size > best["size"]):
                best = {"start": start, "size": size, "huge": huge}
            start = int(header.group(1), 16)
            size = (int(header.group(2), 16) - start) // 1024
            huge = 0
        elif line.startswith("AnonHugePages:"):
            huge = int(line.split()[1])
    if size > 10000 and (best is None or size > best["size"]):
        best = {"start": start, "size": size, "huge": huge}
    return best


def main() -> None:
    result = {}
    for side, binary in BINS.items():
        samples = []
        for _ in range(SAMPLES):
            proc = subprocess.Popen(
                ["taskset", "-c", "4", binary, "prove", FEN,
                 "--seconds", "3", "--memory", "192", "--json"],
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            )
            time.sleep(1.5)
            try:
                samples.append(big_vma(proc.pid))
            except (FileNotFoundError, ProcessLookupError):
                samples.append(None)
            proc.wait()
        result[side] = samples
        huge = [s["huge"] for s in samples if s]
        print(side, "huge kB", huge, "median", statistics.median(huge))
    (HERE / "thp.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
