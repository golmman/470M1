"""Find where two proofs of the same cell first disagree.

At each attacker position, `470MI line PROOF MOVES...` on both proofs gives
fen, the proof's move, the defence list [[SAN, length]...] and `moves`.
If the moves differ, that position is the divergence. Otherwise play the
move plus, among the defences both proofs list, the one with the largest
ours-minus-theirs length (ties: larger ours length, then SAN order), until
a defence list is empty (terminal, no divergence). Cap: 1000 steps.
`--prove S` adds one search from the divergence FEN at defaults.

Blind spots: follows one line, not the whole tree; the greedy defence
choice can walk past an earlier disagreement; line failures abort.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import runs  # noqa: E402
from run_bench import sha256  # noqa: E402


def diverge(binary, ours: Path, theirs: Path) -> dict:
    played = []
    path = []
    while len(path) < 1000:
        o = runs.line(binary, ours, played)
        t = runs.line(binary, theirs, played)
        if o.get("fen") != t.get("fen"):
            raise RuntimeError(
                f"divergence: fens differ after {' '.join(played)!r}: "
                f"{o.get('fen')} vs {t.get('fen')}")
        step = {
            "fen": o["fen"],
            "ours_move": o.get("move"),
            "theirs_move": t.get("move"),
            "ours_moves": o.get("moves"),
            "theirs_moves": t.get("moves"),
            "excess": (o.get("moves") or 0) - (t.get("moves") or 0),
        }
        path.append(step)
        if o.get("move") != t.get("move"):
            return {"path": path, "divergence": {
                "fen": o["fen"],
                "ours": {"move": o.get("move"), "moves": o.get("moves")},
                "theirs": {"move": t.get("move"), "moves": t.get("moves")}}}
        ours_def = dict((san, n) for san, n in o.get("defences") or [])
        theirs_def = dict((san, n) for san, n in t.get("defences") or [])
        if not ours_def or not theirs_def:
            return {"path": path, "divergence": None,
                    "terminal": True}
        step["ours_only_defences"] = sorted(set(ours_def) - set(theirs_def))
        step["theirs_only_defences"] = sorted(set(theirs_def) - set(ours_def))
        common = sorted(set(ours_def) & set(theirs_def))
        defence = min(common, key=lambda s: (
            -(ours_def[s] - theirs_def[s]), -ours_def[s], s))
        step["defence"] = {"san": defence, "ours": ours_def[defence],
                           "theirs": theirs_def[defence]}
        played += [o["move"], defence]
    raise RuntimeError("divergence: 1000 steps without a divergence")


def from_row(row: Path, cell: str):
    summary = json.loads((row / "summary.json").read_text())
    matches = [c for c in summary["cells"] if c["id"].startswith(cell)]
    if len(matches) != 1:
        raise SystemExit(
            f"divergence: {cell!r} matches {len(matches)} row cells")
    cell = matches[0]
    cid = cell["id"]
    return (row / "proofs" / "candidate" / f"{cid}.pvr",
            row / "proofs" / "reference" / f"{cid}.pvr",
            {"id": cid, "cand_mate": cell["cand"]["mate"],
             "ref_mate": cell["ref"]["mate"]})


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("row_dir", nargs="?")
    parser.add_argument("cell", nargs="?")
    parser.add_argument("--bin", required=True)
    parser.add_argument("--ours")
    parser.add_argument("--theirs")
    parser.add_argument("--prove", type=float)
    parser.add_argument("--cpu", type=int, default=1)
    parser.add_argument("--out")
    args = parser.parse_args(argv)

    row_mates = None
    if args.ours and args.theirs:
        ours, theirs = Path(args.ours), Path(args.theirs)
        cell = args.cell or ours.stem
    else:
        if not args.row_dir or not args.cell:
            parser.error("needs ROW_DIR CELL or --ours/--theirs")
        ours, theirs, row_mates = from_row(Path(args.row_dir), args.cell)
        cell = row_mates["id"]

    result = diverge(args.bin, ours, theirs)
    root = result["path"][0]
    out = {
        "cell": cell,
        "binary_sha256": sha256(Path(args.bin)),
        "ours": {"path": str(ours), "sha256": sha256(ours)},
        "theirs": {"path": str(theirs), "sha256": sha256(theirs)},
        "row_mates": row_mates,
        "root": {"fen": root["fen"], "ours_moves": root["ours_moves"],
                 "theirs_moves": root["theirs_moves"],
                 "excess": root["excess"]},
        "steps": len(result["path"]),
        "path": result["path"],
        "divergence": result["divergence"],
    }
    if args.prove and result["divergence"]:
        out["prove"] = runs.prove(
            args.bin, result["divergence"]["fen"],
            ["--seconds", str(args.prove), "--memory", "192",
             "--threads", "1", "--json"],
            cpu=args.cpu)
    if args.out:
        Path(args.out).write_text(json.dumps(out, indent=2) + "\n")
    div = result["divergence"]
    if div:
        print(f"{cell}: divergence at {div['fen']}")
        print(f"  ours   {div['ours']['move']} lasts {div['ours']['moves']}")
        print(f"  theirs {div['theirs']['move']} lasts "
              f"{div['theirs']['moves']}")
    else:
        print(f"{cell}: no divergence in {len(result['path'])} steps")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
