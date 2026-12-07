#!/usr/bin/env python3
"""Budget and allocation probe for plan18: the auto split at six budgets.

The unit tests pin `split` and `plan`; this runs the candidate binary on
`core` at each budget and records what it found and the memo it allocated.
"""
import json
import subprocess
import sys
from pathlib import Path

BIN = Path(sys.argv[1] if len(sys.argv) > 1
           else "/tmp/470M1-plan18/candidate/target/release/470MI")
CORE = "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1"
CASES = [(192, 10), (192, 30), (192, 60), (128, 10), (64, 10), (16, 1)]

rows = []
for memory, seconds in CASES:
    run = subprocess.run(
        ["taskset", "-c", "4", str(BIN), "prove", CORE, "--seconds",
         str(seconds), "--memory", str(memory), "--json"],
        capture_output=True, text=True, check=False,
    )
    lines = [line for line in run.stdout.splitlines() if line.startswith("{")]
    row = json.loads(lines[-1]) if lines else {}
    rows.append({
        "memory_mb": memory,
        "seconds": seconds,
        "returncode": run.returncode,
        "found": row.get("found"),
        "mate": row.get("mate"),
        "ms": row.get("ms"),
        "memo_mb": row.get("memo_mb"),
    })

out = Path(__file__).with_name("gate2.json")
out.write_text(json.dumps(rows, indent=2) + "\n")
print(json.dumps(rows, indent=2))
