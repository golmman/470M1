#!/usr/bin/env python3
"""Profile the pinned provari oracle on two census cells and categorise it.

Evidence helper for `guided` plan5: the 44.8% "child generation + legality"
reading. It runs the oracle under callgrind with the same position, guide and
memory as our census run, parses `callgrind_annotate`'s self cost, and folds
provari's function names into plan4's category names
(`../plan4/census/apportion.json`) so the two runs can be read side by side.

It writes `census.json` beside itself. This is a diagnostic, not a booked
measurement: one run per binary, no repeats, tick counts matched but not the
trajectory. The bench driver remains the authority for rows.
"""

import argparse
import hashlib
import json
import platform
import re
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
CELLS = {
    "core": "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
    "18985b7b1ff9": "rnbqk1nr/p2pp2p/2p3p1/1p2Pp2/3P4/2NB4/PPP2PPP/R1BQK2R w KQkq - 0 1",
}
# plan4 charged our `child_effect_with_occupancy` (which carries the child's
# check bit) to generation; provari computes that bit in `checked_after`,
# which its own expansion also calls while generating. It is counted here
# under `movegen legality` first and reported both ways.
CHECKED_AFTER = ">::checked_after"

# The plan4 mapping, translated to provari's symbols. First match wins.
RULES = [
    ("guide", ["nnue", "model::", "logf", "powf", "expf", "dfpn>::features",
               "transform_for", "change_rows", "sum_threats", "output_for",
               "::follow", "restart_piece"]),
    ("child generation", ["pseudo_legal", "::plain", "::material", "::threats",
                          "::connectable", "mover>::new", "position>::play",
                          "::effect", "pawn_moves_to", "replies", "blast",
                          "exploding_capture", "::children", "open_group"]),
    ("movegen legality", ["position>::legal", "::legal_in", "gives_check",
                          "::exposes", "attackers_to", "checked_after",
                          "attacks::attacks", "queen_attacks"]),
    ("numbers/iteration", ["::evaluate", "read_filter", "on_line", "simulate",
                           "::mid", "::exposed", "::recomputed", "::solve",
                           "::record", "::scale", "::mated", "defence",
                           "proven", "::store", "::scored"]),
    ("table probe/store", ["table::", "prefetch_child"]),
    ("proof/walk", ["proofs::", "record_proof", "keep_attacker",
                    "replay_threat", "add_proof"]),
    ("allocator/libc", ["libc", "__gi_", "memset", "malloc", "calloc",
                        "memcpy", "free", "_int_", "ld-linux", "dl-"]),
]

ROW = re.compile(r"\s*([\d,]+) \(\s*[\d.]+%\)\s+(.*)")


def category(name):
    key = name.replace("'2", "").lower()
    for label, needles in RULES:
        if any(needle in key for needle in needles):
            return label
    return "unattributed/app"


def parse(annotate):
    total = 0
    rows = {}
    for line in annotate.splitlines():
        match = ROW.match(line)
        if not match:
            continue
        instructions = int(match.group(1).replace(",", ""))
        # Function names contain spaces (`<Atomic as Variant>::children`), so
        # take the rest of the line and drop the object path, if any.
        name = match.group(2).split(" [")[0].strip()
        if name.startswith("PROGRAM"):
            total = instructions
            continue
        rows[name] = instructions
    categories = {}
    for name, instructions in rows.items():
        label = category(name)
        categories[label] = categories.get(label, 0) + instructions
    shares = {k: round(v / total, 4) for k, v in categories.items()}
    combined = categories.get("child generation", 0) + categories.get(
        "movegen legality", 0)
    checked = sum(v for k, v in rows.items() if CHECKED_AFTER in k)
    return {
        "instructions": total,
        "categories": categories,
        "shares": shares,
        "children_and_legality": {
            "instructions": combined,
            "share": round(combined / total, 4),
            "with_checked_after_as_generation": {
                "generation_share": round(
                    (categories.get("child generation", 0) + checked) / total, 4),
                "legality_share": round(
                    (categories.get("movegen legality", 0) - checked) / total, 4),
            },
        },
        "top": sorted(
            ({"function": n, "instructions": i} for n, i in rows.items()),
            key=lambda r: -r["instructions"])[:20],
    }


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def run(binary, fen, nodes, output):
    command = [
        "valgrind", "--tool=callgrind",
        f"--callgrind-out-file={output}",
        binary, "prove", fen,
        "--guide", "model", "--threads", "1", "--memory", "192",
        "--nodes", str(nodes),
    ]
    done = subprocess.run(command, capture_output=True, text=True)
    if done.returncode != 0:
        raise SystemExit(f"oracle run failed: {done.stderr[-800:]}")
    annotate = subprocess.run(
        ["callgrind_annotate", "--threshold=100", "--auto=no", str(output)],
        capture_output=True, text=True).stdout
    return command, parse(annotate)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--oracle", required=True)
    parser.add_argument("--cells", default=",".join(CELLS))
    parser.add_argument("--nodes", type=int, default=13559,
                        help="the tick count our plan5 baseline reported")
    parser.add_argument("--out", default=str(HERE / "census.json"))
    parser.add_argument("--ours", default=str(HERE.parent.parent / "plan4"
                                              / "census" / "apportion.json"),
                        help="plan4 apportion.json, the our-side reading")
    args = parser.parse_args()

    ours = json.loads(Path(args.ours).read_text())
    version = subprocess.run([args.oracle, "version"], capture_output=True,
                             text=True).stdout.strip()
    result = {
        "session": "guided plan5 follow-up",
        "status": "diagnostic only; not a booked row: one run per binary, no "
                  "repeats; tick counts matched, trajectories differ (table "
                  "geometry), so shares are the comparison and Ir/tick is "
                  "indicative",
        "host": platform.node(),
        "oracle": {
            "source": "aiorla/provari",
            "commit": "b87d179c01ef8eae92a8ae93e4ca8b3df924dd71",
            "pin": "v0.5.0, external process, never committed",
            "binary": args.oracle,
            "sha256": sha256(args.oracle),
            "version": version,
        },
        "command": "valgrind --tool=callgrind <oracle> prove <fen> "
                   "--guide model --threads 1 --memory 192 --nodes "
                   f"{args.nodes}",
        "mapping": "plan4 census/apportion.json, translated to provari's "
                   "symbols; a function is charged to the first rule matching "
                   "its name. Our child check lives in "
                   "child_effect_with_occupancy (generation); provari's in "
                   "checked_after, reported under both readings.",
        "cells": {},
    }

    with tempfile.TemporaryDirectory() as tmp:
        for cell in args.cells.split(","):
            command, reading = run(args.oracle, CELLS[cell], args.nodes,
                                   Path(tmp) / f"{cell}.out")
            own = ours["cells"][cell]
            own_share = {k: v["share"] for k, v in own["categories"].items()}
            result["cells"][cell] = {
                "fen": CELLS[cell],
                "reference": reading,
                "ours": {
                    "instructions": own["total"],
                    "categories": {k: v["ir"] for k, v in own["categories"].items()},
                    "shares": own_share,
                    "children_and_legality": {
                        "share": round(
                            own_share.get("child generation", 0)
                            + own_share.get("movegen legality", 0), 4),
                    },
                    "source": "plan4/census/apportion.json",
                },
            }
            print(f"{cell}: reference {reading['instructions']:,} Ir, "
                  f"children+legality {reading['children_and_legality']['share']:.2%}"
                  f"; ours {own['total']:,} Ir, "
                  f"{result['cells'][cell]['ours']['children_and_legality']['share']:.2%}")

    Path(args.out).write_text(json.dumps(result, indent=2) + "\n")
    print(f"wrote {args.out}")


if __name__ == "__main__":
    main()
