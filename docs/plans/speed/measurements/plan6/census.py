#!/usr/bin/env python3
"""Plan 6 census: per-call instructions and calls per node for two crate facts.

One-off for plan 6 (PD22: `bench/profile.py` aggregates by source area, not
per symbol; the per-call probe under `../movegen/measurements/plan5/probe/`
is a different, 2.10.0 harness). Runs
the ten-FEN hot-path probe through a no-PGO debug-info build of each pin
under callgrind, parses self `Ir` and `calls=` for the two target functions,
and divides by the run's `nodes`. Two passes are compared for the gate 6 1%
reproduction bar. Raw callgrind files stay under /tmp and are not committed.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import shutil
import subprocess
from pathlib import Path

FENS = [
    "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "rn2k2r/pp3ppp/2p5/3pP3/8/2N5/PPP2PPP/R3K2R w KQkq d6 0 1",
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3",
    "k7/8/3npn2/4P3/8/8/3nnn2/3nKn2 w - - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    "r1b1Brk1/ppp5/6pp/3p4/5p2/P3PP2/1P4PP/R4RK1 b - - 1 15",
    "rnbqkbnr/ppp4p/4p1p1/3pNp2/7Q/4P3/PPPP1PPP/RNB1KB1R b KQkq - 1 5",
    "8/6kp/8/6P1/8/8/8/K7 b - - 0 1",
]
TARGETS = {
    "castling_rights_after": "castling_rights_after",
    "child_effect_with_occupancy": "child_effect_with_occupancy",
}
COST = re.compile(r"^(0x[0-9a-f]+|\*|\+[0-9]+)\s+(\d+)")


def parse_calls(path: Path, targets: dict[str, str]) -> dict:
    """Self Ir and call count for every symbol whose name contains a target."""
    out = {name: {"ir": 0, "calls": 0, "symbols": set()} for name in targets}
    fn = None
    cfn = None
    skip = False
    for line in path.read_text(errors="replace").splitlines():
        if line.startswith("fn="):
            fn = line[3:]
            cfn = None
            skip = False
        elif line.startswith("cfn="):
            cfn = line[4:]
        elif line.startswith("calls="):
            skip = True
            if cfn:
                n = int(line.split()[0].split("=")[1])
                for name, needle in targets.items():
                    if needle in cfn:
                        out[name]["calls"] += n
                        out[name]["symbols"].add(cfn)
        elif line.startswith(("fl=", "fi=", "fe=", "cfi=", "cfl=", "cfe=")):
            continue
        elif COST.match(line):
            if skip:
                skip = False
                continue
            if fn:
                for name, needle in targets.items():
                    if needle in fn:
                        out[name]["ir"] += int(line.split()[1])
                        out[name]["symbols"].add(fn)
    for v in out.values():
        v["symbols"] = sorted(v["symbols"])
    return out


def run_one(binary: Path, fen: str, evals: int, cpu: str, raw: Path, tag: str):
    cg = raw / f"{tag}.callgrind"
    done = subprocess.run(
        ["taskset", "-c", cpu, "valgrind", "--tool=callgrind",
         "--dump-instr=yes", "--dump-line=no", "--compress-strings=no",
         "--compress-pos=no", "--demangle=no",
         f"--callgrind-out-file={cg}", str(binary), "prove", fen,
         "--seconds", "10", "--memory", "192", "--json", "--threads", "1",
         "--evals", str(evals)],
        capture_output=True, text=True, check=False)
    row = json.loads(done.stdout.strip().splitlines()[-1])
    counts = parse_calls(cg, TARGETS)
    cg.unlink(missing_ok=True)
    return {
        "fen": fen,
        "nodes": row["nodes"],
        "child_evals": row["child_evals"],
        "found": row["found"],
        "mate": row.get("mate"),
        "ms": row["ms"],
        "functions": counts,
    }


def pass_(binary: Path, evals: int, cpu: str, raw: Path, tag: str):
    return [run_one(binary, fen, evals, cpu, raw, f"{tag}-{i}")
            for i, fen in enumerate(FENS)]


def aggregate(runs):
    out = {}
    for name in TARGETS:
        ir = sum(r["functions"][name]["ir"] for r in runs)
        calls = sum(r["functions"][name]["calls"] for r in runs)
        nodes = sum(r["nodes"] for r in runs)
        out[name] = {
            "ir": ir,
            "calls": calls,
            "nodes": nodes,
            "instructions_per_call": ir / calls if calls else None,
            "calls_per_node": calls / nodes if nodes else None,
        }
    return out


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--bin", required=True)
    p.add_argument("--out", required=True)
    p.add_argument("--evals", type=int, default=200000)
    p.add_argument("--cpu", default="4")
    p.add_argument("--raw", default="/tmp/470M1-plan6-census")
    args = p.parse_args(argv)
    raw = Path(args.raw)
    raw.mkdir(parents=True, exist_ok=True)
    binary = Path(args.bin)
    passes = [pass_(binary, args.evals, args.cpu, raw, f"p{k}")
              for k in (1, 2)]
    aggs = [aggregate(runs) for runs in passes]
    repro = {}
    for name in TARGETS:
        a, b = aggs[0][name], aggs[1][name]
        repro[name] = {}
        for key in ("instructions_per_call", "calls_per_node"):
            if a[key] is None or b[key] is None:
                # An inlined helper has no out-of-line call on either pass:
                # `instructions_per_call` is undefined, not unreproduced.
                repro[name][key] = 0.0 if a[key] is None and b[key] is None else None
            elif a[key] == 0:
                repro[name][key] = 0.0 if b[key] == 0 else None
            else:
                repro[name][key] = abs(a[key] - b[key]) / a[key]
    out = {
        "binary": str(binary),
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "evals": args.evals,
        "cpu": args.cpu,
        "fens": FENS,
        "targets": TARGETS,
        "passes": passes,
        "aggregate": aggs,
        "reproduction_relative_difference": repro,
        "reproduce_within_1pct": all(
            v is not None and v <= 0.01
            for d in repro.values() for v in d.values()),
    }
    Path(args.out).write_text(json.dumps(out, indent=2) + "\n")
    print(json.dumps({"aggregate": aggs, "reproduction": repro,
                      "reproduce_within_1pct":
                      out["reproduce_within_1pct"]}, indent=2))
    return 0 if out["reproduce_within_1pct"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
