"""Split a booked row into tree size and time per node, by position band.

From ROW_DIR/results.json and ROW_DIR/summary.json take every cell with
status "claimed" and, per side over its found runs, the median wall_s,
median self-reported search ms and median nodes. Wall factor
`W = cand_wall / ref_wall` splits into node ratio `N = cand_nodes /
ref_nodes` and per-node ratio `P = S / N`, where the search factor
`S = cand_ms / ref_ms`; S and P are null when either side's median ms is
under 20 (1 ms timer resolution). `outside_ms` is the per-side median of
`wall_s * 1000 - ms`. `ref` means the left side of the comparison: the
reference in a reference row, the baseline in a `--baseline-bin` row
(cells key it `base`, rows side it `base`; output keys stay `ref_*`).
A found run whose `ms` is null or missing nulls that side's median ms
and outside_ms, and the cell's S and P, the same as the <20 ms rule.
Band comes from the reference median wall:
*short* < 0.2 s, *long* >= 0.5 s, else *mid*. Aggregates are geomeans per
band plus *all*; S and P geomeans run over their non-null cells only.

Blind spots: relies on each binary's self-reported `ms` starting its
timer at a comparable point and on nodes being counted alike; medians of
three repeats; cells the row did not claim are invisible.
"""

from __future__ import annotations

import argparse
import json
import math
import statistics
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

MS_RESOLUTION = 20
SHORT_S = 0.2
LONG_S = 0.5
BANDS = ("short", "mid", "long")


def geomean(values):
    return math.exp(sum(math.log(v) for v in values) / len(values))


def band_of(ref_wall_s: float) -> str:
    if ref_wall_s < SHORT_S:
        return "short"
    if ref_wall_s >= LONG_S:
        return "long"
    return "mid"


def split(summary: dict, results: dict) -> dict:
    """The band split of an in-memory summary and results (`{"rows": ...}`).

    See the module docstring: `ref` is the left side — `base` when the
    cell has a `base` key — and a side with a null/missing run `ms` gets
    null median ms, outside_ms, S and P.
    """
    runs = {}
    for r in results["rows"]:
        if r["found"]:
            runs.setdefault((r["id"], r["side"]), []).append(r)

    cells = []
    for cell in summary["cells"]:
        if cell["status"] != "claimed":
            continue
        cid = cell["id"]
        rec = {"id": cid}
        med = {}
        left = "base" if "base" in cell else "ref"
        for side in ("ref", "cand"):
            name = left if side == "ref" else "cand"
            found = runs[(cid, name)]
            mss = [r.get("ms") for r in found]
            untimed = None in mss
            med[side] = {
                "wall_s": statistics.median(r["wall_s"] for r in found),
                "ms": None if untimed else statistics.median(mss),
                "nodes": statistics.median(r["nodes"] for r in found),
                "outside_ms": None if untimed else statistics.median(
                    r["wall_s"] * 1000 - r["ms"] for r in found),
            }
            rec[f"{side}_wall_s"] = med[side]["wall_s"]
            rec[f"{side}_ms"] = med[side]["ms"]
            rec[f"{side}_nodes"] = med[side]["nodes"]
            rec[f"{side}_outside_ms"] = med[side]["outside_ms"]
            rec[f"{side}_mate"] = cell[name]["mate"]
        rec["band"] = band_of(med["ref"]["wall_s"])
        rec["W"] = med["cand"]["wall_s"] / med["ref"]["wall_s"]
        rec["N"] = med["cand"]["nodes"] / med["ref"]["nodes"]
        if (med["ref"]["ms"] is None or med["cand"]["ms"] is None
                or med["ref"]["ms"] < MS_RESOLUTION
                or med["cand"]["ms"] < MS_RESOLUTION):
            rec["S"] = rec["P"] = None
        else:
            rec["S"] = med["cand"]["ms"] / med["ref"]["ms"]
            rec["P"] = rec["S"] / rec["N"]
        cells.append(rec)

    bands = {}
    for name in (*BANDS, "all"):
        group = cells if name == "all" else [
            c for c in cells if c["band"] == name]
        timed = [c for c in group if c["S"] is not None]
        bands[name] = {
            "count": len(group),
            "W": geomean([c["W"] for c in group]) if group else None,
            "N": geomean([c["N"] for c in group]) if group else None,
            "timed_count": len(timed),
            "S": geomean([c["S"] for c in timed]) if timed else None,
            "P": geomean([c["P"] for c in timed]) if timed else None,
        }

    return {"cells": cells, "bands": bands}


def decompose(row: Path) -> dict:
    summary = json.loads((row / "summary.json").read_text())
    results = json.loads((row / "results.json").read_text())
    out = split(summary, results)
    out["row_dir"] = str(row)
    return out


def _round(value):
    if isinstance(value, float):
        return round(value, 4)
    if isinstance(value, dict):
        return {k: _round(v) for k, v in value.items()}
    if isinstance(value, list):
        return [_round(v) for v in value]
    return value


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("row_dir")
    parser.add_argument("--out")
    args = parser.parse_args(argv)
    out = _round(decompose(Path(args.row_dir)))
    text = json.dumps(out, indent=2)
    if args.out:
        Path(args.out).write_text(text + "\n")
    print(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
