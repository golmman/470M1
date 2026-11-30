#!/usr/bin/env python3
"""Process-wall floor of one `prove --evals 1` call, repeated.

Evidence helper for `guided` plan4 (`G8`): the fixed cost every candidate run
pays before the search, split into load and digest. It writes `timings.json`
beside itself; the bench driver remains the authority for interleaved rows.

Usage:
  python3 timing.py --bin target/release/470MI --out timings.json \
      --fen '<FEN>' --repeats 5
"""

import argparse
import json
import platform
import statistics
import subprocess
import time
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
CORE = "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1"
EASY = "rnbq1b1r/pp1p1kpp/2p1pp1n/8/3PP1P1/2N2N2/PPP2P1P/R1BQKB1R w KQ - 0 1"

CASES = {
    "none": ["--guide", "none"],
    "model": ["--guide", "model"],
    "model-json": ["--guide", "model", "--json"],
}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--bin", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--fen", default=CORE)
    parser.add_argument("--repeats", type=int, default=5)
    parser.add_argument("--evals", type=int, default=1)
    parser.add_argument("--model", default=str(ROOT / "data/model.json"))
    parser.add_argument("--network", default=str(ROOT / "data/network.nnue"))
    parser.add_argument("--bundled", action="store_true",
                        help="a --features bundled-data binary: name no data path")
    args = parser.parse_args()

    binary = str(Path(args.bin).resolve())
    timings = {}
    for name, extra in CASES.items():
        command = [binary, "prove", args.fen, "--evals", str(args.evals)]
        command += extra
        if "model" in name and not args.bundled:
            command += ["--model", args.model, "--network", args.network]
        walls = []
        for _ in range(args.repeats):
            started = time.perf_counter()
            proc = subprocess.run(command, capture_output=True, text=True,
                                  timeout=args.evals + 120, check=False)
            walls.append(round(time.perf_counter() - started, 4))
            if proc.returncode != 0:
                raise SystemExit(f"{name}: exit {proc.returncode}\n"
                                 f"{proc.stderr}")
        timings[name] = {
            "walls_ms": [round(w * 1000, 1) for w in walls],
            "median_ms": round(statistics.median(walls) * 1000, 1),
            "min_ms": round(min(walls) * 1000, 1),
            "max_ms": round(max(walls) * 1000, 1),
            "cmd": command,
        }
        print(f"{name}: median {timings[name]['median_ms']} ms "
              f"({timings[name]['min_ms']}..{timings[name]['max_ms']})")

    data = {
        "date": datetime.now(timezone.utc).isoformat(),
        "host": platform.node(),
        "platform": platform.platform(),
        "binary": binary,
        "evals": args.evals,
        "repeats": args.repeats,
        "fen": args.fen,
        "timings": timings,
    }
    path = HERE / args.out
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n")
    print(f"wrote {path}")


if __name__ == "__main__":
    main()
