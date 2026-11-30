#!/usr/bin/env python3
"""Run one candidate binary on named cells at a fixed budget and record it.

Evidence helper for `guided` plan3: the step-1 baseline and the step-3
default-off check. It writes `results.json` (counters, mate, proof sha256)
and `proofs/<id>.pvr` beside itself; the bench driver remains the authority
for interleaved rows.
"""

import argparse
import hashlib
import json
import platform
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
GUARD = {
    "core": "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
    "easy-win": "rnbq1b1r/pp1p1kpp/2p1pp1n/8/3PP1P1/2N2N2/PPP2P1P/R1BQKB1R w KQ - 0 1",
    "deep-win": "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1",
}


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--bin", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--guide", default="hand")
    parser.add_argument("--cells", required=True, help="comma-separated short names")
    parser.add_argument("--set", default=None,
                        help="a bench set JSON whose cell ids may be named")
    parser.add_argument("--model", default=str(ROOT / "data/model.json"))
    parser.add_argument("--network", default=str(ROOT / "data/network.nnue"))
    parser.add_argument("--seconds", type=float, default=10.0)
    parser.add_argument("--memory", type=int, default=192)
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument("--grade", action="store_true")
    parser.add_argument("--bundled", action="store_true",
                        help="a --features bundled-data binary: name no data path")
    parser.add_argument("--extra", nargs="*", default=[])
    args = parser.parse_args()

    out = HERE / args.out
    proofs = out / "proofs"
    proofs.mkdir(parents=True, exist_ok=True)
    cells = [name.strip() for name in args.cells.split(",") if name.strip()]
    known = dict(GUARD)
    if args.set:
        for cell in json.loads(Path(args.set).read_text())["cells"]:
            known[cell["id"]] = cell["fen"]
    unknown = [name for name in cells if name not in known]
    if unknown:
        sys.exit(f"unknown cell(s): {', '.join(unknown)}")
    rows = []
    for name in cells:
        fen = known[name]
        proof = proofs / f"{name}.pvr"
        command = [
            str(Path(args.bin).resolve()), "prove", fen,
            "--seconds", str(args.seconds), "--memory", str(args.memory),
            "--guide", args.guide, "--seed", str(args.seed), "--json",
            "--proofs", str(proof),
        ]
        if args.guide == "model" and not args.bundled:
            command += ["--model", args.model, "--network", args.network]
        if args.grade:
            command += ["--grade"]
        command += args.extra
        started = datetime.now(timezone.utc)
        before = time.monotonic()
        process = subprocess.run(command, text=True, capture_output=True,
                                 timeout=args.seconds + 120, check=False)
        lines = [line for line in (process.stdout + process.stderr).splitlines()
                 if line.startswith("{")]
        if not lines:
            sys.exit(f"{name}: no JSON result\n{process.stderr}")
        result = json.loads(lines[-1])
        wall = round(time.monotonic() - before, 3)
        rows.append({
            "id": name,
            "fen": fen,
            "started": started.isoformat(),
            "wall_s": wall,
            "returncode": process.returncode,
            "found": result.get("found"),
            "mate": result.get("mate"),
            "nodes": result.get("nodes"),
            "child_evals": result.get("child_evals"),
            "expansions": result.get("expansions"),
            "ms": result.get("ms"),
            "grade": result.get("grade"),
            "proof_sha256": sha256(proof) if proof.is_file() else None,
            "cmd": command,
        })
        print(f"{name}: mate {rows[-1]['mate']} nodes {rows[-1]['nodes']} "
              f"evals {rows[-1]['child_evals']} proof {rows[-1]['proof_sha256']}")
    data = {
        "date": datetime.now(timezone.utc).isoformat(),
        "host": platform.node(),
        "platform": platform.platform(),
        "binary": str(Path(args.bin).resolve()),
        "binary_sha256": sha256(args.bin),
        "guide": args.guide,
        "grade": args.grade,
        "seconds": args.seconds,
        "memory_mb": args.memory,
        "seed": args.seed,
        "digests": {
            "model": sha256(args.model) if args.guide == "model" else None,
            "network": sha256(args.network) if args.guide == "model" else None,
        },
        "rows": rows,
    }
    (out / "results.json").write_text(json.dumps(data, indent=2) + "\n")
    (out / "README.md").write_text(
        f"# {args.out}\n\nOne binary, one host, one session. `results.json` "
        f"holds the counters and proof digests; `proofs/` the exported `.pvr`.\n"
    )
    print(f"wrote {out / 'results.json'}")


if __name__ == "__main__":
    main()
