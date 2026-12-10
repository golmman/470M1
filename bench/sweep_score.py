"""Score a `sweep.py` directory: per arm, node ratios over the long pairs.

    sweep_score.py DIR [--long-from DIR] [--group NAME=FILE ...] [--out FILE]

r = arm nodes / base nodes on the same (cell, seed), over the counted runs
(not `excluded`; the last attempt) of pairs `sweep.py` did not drop and
whose base found a win. An arm run `lost` (unproved within its budget)
counts at r = 3. A cell is long if the base of `--long-from` (default: DIR)
has a median `child_evals` over its seeds >= 4M, every base row counted,
a dropped pair's included (a censored seed still shows length). A cell
absent from `--long-from`'s base is short and listed in `unknown_length`.

`--group NAME=FILE` (repeatable) names the cells of a cell file
(`{"cells": [{"id": ...}]}`); without one every cell is in group `all`. A
swept cell in no group is an error (exit 2).

Per arm: `score` = geomean of r over the long pairs, the same per group
and over the short pairs; lost runs and lost cells, long and short apart;
better / worse = long pairs at r <= 0.95 / r >= 1.05. Per sweep: counted
wall stops and the long pairs dropped. JSON to stdout or `--out`. It books
nothing and decides nothing: no bar, no verdict.

Generalises tune plan 1's one-off `decide.py` (its statistic, without the
verdict); the `PD22` second use.

Blind spots: nodes, not wall; a group's score has as many pairs as it has
long cells times seeds, which may be few.
"""

from __future__ import annotations

import argparse
import json
import math
import statistics
import sys
from pathlib import Path

LONG_EVALS = 4_000_000
LOST_R = 3.0
COUNTERS = ("mate", "nodes", "child_evals", "expansions")


def geomean(values):
    values = list(values)
    if not values:
        return None
    return math.exp(sum(math.log(v) for v in values) / len(values))


def load(directory):
    """(results, final counted run per (arm, cell, seed), dropped pairs,
    latest base row per (cell, seed) counting excluded ones)."""
    data = json.loads((Path(directory) / "results.json").read_text())
    final = {}
    for r in data["runs"]:
        if r.get("excluded"):
            continue
        key = (r["arm"], r["cell"], r["seed"])
        if key not in final or r.get("attempt", 1) > final[key].get("attempt", 1):
            final[key] = r
    dropped = {(d["cell"], d["seed"]) for d in data.get("dropped", [])}
    base_all = {}
    for r in data["runs"]:
        if r["arm"] != "base":
            continue
        key = (r["cell"], r["seed"])
        if key not in base_all or r.get("attempt", 1) > base_all[key].get("attempt", 1):
            base_all[key] = r
    return data, final, dropped, base_all


def long_cells(base_all):
    evals = {}
    for (cell, _), r in base_all.items():
        if r.get("child_evals") is not None:
            evals.setdefault(cell, []).append(r["child_evals"])
    return {c: statistics.median(v) >= LONG_EVALS for c, v in evals.items()}


def score(directory, long_from=None, groups=None):
    data, final, dropped, base_all = load(directory)
    is_long = long_cells(load(long_from)[3] if long_from else base_all)
    cells = [c["id"] for c in data["cells"]]
    group_of = {}
    for name, ids in (groups or {"all": cells}).items():
        for c in ids:
            group_of.setdefault(c, name)
    missing = [c for c in cells if c not in group_of]
    if missing:
        raise ValueError(f"cells in no group: {', '.join(missing)}")
    names = list(dict.fromkeys(group_of[c] for c in cells))
    seeds = data["seeds"]
    long_ = {c: bool(is_long.get(c)) for c in cells}
    walls = [{"arm": a, "cell": c, "seed": s, "stop": r["stop"]}
             for (a, c, s), r in sorted(final.items(), key=str)
             if (c, s) not in dropped and r["stop"] not in ("found", "lost")]
    out = {
        "dir": str(directory),
        "long_from": str(long_from or directory),
        "seeds": seeds,
        "long_cells": {g: [c for c in cells if long_[c] and group_of[c] == g] for g in names},
        "unknown_length": [c for c in cells if c not in is_long],
        "validity": {
            "counted_wall_stops": walls,
            "long_pairs": sum(long_.values()) * len(seeds),
            "long_pairs_dropped": sum(1 for (c, _) in dropped if long_.get(c)),
            "dropped": sorted([c, s] for (c, s) in dropped),
        },
        "arms": {},
    }
    base_pairs = sorted((c, s) for (a, c, s) in final if a == "base")
    for arm in data["arms"]:
        rs = {g: [] for g in names}
        short, per_pair = [], {}
        lost = {"long": set(), "short": set()}
        lost_runs = {"long": 0, "short": 0}
        better = worse = 0
        differs = False
        for c, s in base_pairs:
            base, run = final[("base", c, s)], final.get((arm, c, s))
            if (c, s) in dropped or run is None or base["stop"] != "found":
                continue
            differs |= any(run.get(k) != base.get(k) for k in COUNTERS)
            band = "long" if long_[c] else "short"
            if run["stop"] == "lost":
                r = LOST_R
                lost[band].add(c)
                lost_runs[band] += 1
            else:
                r = run["nodes"] / base["nodes"]
            per_pair[f"{c}:{s}"] = r
            if long_[c]:
                rs[group_of[c]].append(r)
                better += r <= 0.95
                worse += r >= 1.05
            else:
                short.append(r)
        long_rs = [r for g in names for r in rs[g]]
        out["arms"][arm] = {
            "env": data["arms"][arm],
            "score": geomean(long_rs), "n": len(long_rs),
            "groups": {g: {"score": geomean(rs[g]), "n": len(rs[g])} for g in names},
            "short": geomean(short), "n_short": len(short),
            "lost_runs": lost_runs,
            "lost_cells": sorted(lost["long"]), "lost_short_cells": sorted(lost["short"]),
            "better": better, "worse": worse,
            "counters_differ": differs, "r": per_pair,
        }
    return out


def parse_group(text):
    name, sep, path = text.partition("=")
    if not sep or not name or not path:
        raise argparse.ArgumentTypeError(f"expected NAME=FILE, got {text!r}")
    return name, [c["id"] for c in json.loads(Path(path).read_text())["cells"]]


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("dir")
    p.add_argument("--long-from")
    p.add_argument("--group", action="append", type=parse_group, default=[])
    p.add_argument("--out")
    o = p.parse_args(argv)
    try:
        res = score(o.dir, o.long_from, dict(o.group) or None)
    except ValueError as e:
        print(f"sweep_score: {e}", file=sys.stderr)
        return 2
    text = json.dumps(res, indent=1) + "\n"
    if o.out:
        Path(o.out).write_text(text)
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
