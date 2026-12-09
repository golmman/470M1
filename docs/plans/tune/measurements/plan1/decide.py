"""One-off: tune plan 1's pre-registered statistic, gates 4, 6, 7 and verdict.

Written before any arm ran (plan 1, Design 7 and Gates). No tool fits: the
formula is this plan's, and `bench/sweep.py` decides nothing by design.

    decide.py --cells S.json U.json --selection DIR [--confirmation DIR] --out FILE

r = arm nodes / base nodes on the same (cell, seed); an arm run unproved
within its budget is a lost run at r = 3. A cell is long if the selection
base's median child_evals over its seeds is >= 4M (a base-censored seed
counts at its child_evals, i.e. >= the budget); the long set is fixed by the
selection base and reused for confirmation. Score = geomean of r over the
long (cell, seed) pairs that were not dropped; also per group (S, U) and
over the short cells (diagnostic only).

Recorded interpretations (Detail, fixed before data):
- "lost runs on at most one cell" counts distinct cells with a lost run among
  the scored (long) pairs; lost short cells are reported, never gated.
- A group with no long pair has no score, and a missing U score fails its
  "U <= 1.00" clause.
- Gate 6's 10% is dropped long pairs / all long pairs of the base, per sweep.
- Gate 4 compares (mate, nodes, child_evals, expansions) on any counted pair.
- Better / worse: r <= 0.95 / r >= 1.05 per long pair (diagnostic).

Blind spots: one constant at a time; nodes, not wall; U's long group is
small.
"""
from __future__ import annotations

import argparse
import json
import math
import statistics
from pathlib import Path

LONG_EVALS = 4_000_000
LOST_R = 3.0
COUNTERS = ("mate", "nodes", "child_evals", "expansions")
SELECTION = {"score": 0.95, "u": 1.00, "lost_cells": 1}
CONFIRMATION = {"score": 0.96, "u": 1.00, "lost_cells": 1}
FLAT = (0.95, 1.05)


def geomean(values):
    values = list(values)
    if not values:
        return None
    return math.exp(sum(math.log(v) for v in values) / len(values))


def load(directory):
    data = json.loads((Path(directory) / "results.json").read_text())
    counted = [r for r in data["runs"] if not r.get("excluded")]
    by = {}
    for r in counted:
        by.setdefault((r["arm"], r["cell"], r["seed"]), []).append(r)
    final = {k: max(v, key=lambda r: r.get("attempt", 1)) for k, v in by.items()}
    dropped = {(d["cell"], d["seed"]) for d in data.get("dropped", [])}
    base_all = {}
    for r in data["runs"]:
        if r["arm"] == "base":
            key = (r["cell"], r["seed"])
            if key not in base_all or r.get("attempt", 1) > base_all[key].get("attempt", 1):
                base_all[key] = r
    data["_base_all"] = base_all
    return data, final, dropped


def long_cells(base_all, cells):
    """Every base row counts here, a dropped pair's included (sweep.py marks
    a dropped pair's base `excluded`; a censored seed still shows length)."""
    out = {}
    for cell in cells:
        evals = [r["child_evals"] for (c, s), r in base_all.items()
                 if c == cell and r.get("child_evals") is not None]
        out[cell] = bool(evals) and statistics.median(evals) >= LONG_EVALS
    return out


def arm_stats(data, final, dropped, group_of, is_long):
    arms = list(data["arms"])
    seeds = data["seeds"]
    base_pairs = [(c, s) for (a, c, s) in final if a == "base"]
    long_pairs = [(c, s) for (c, s) in base_pairs if is_long.get(c)]
    out = {"gate6": {}, "arms": {}}
    walls = [{"arm": a, "cell": c, "seed": s, "stop": r["stop"]}
             for (a, c, s), r in final.items()
             if (c, s) not in dropped and r["stop"] not in ("found", "lost")]
    n_long_all = sum(1 for c in group_of if is_long.get(c)) * len(seeds)
    n_long_dropped = sum(1 for (c, s) in dropped if is_long.get(c))
    out["gate6"] = {
        "counted_wall_stops": walls,
        "long_pairs": n_long_all,
        "long_pairs_dropped": n_long_dropped,
        "dropped": sorted([list(p) for p in dropped]),
        "pass": not walls and n_long_dropped <= 0.10 * n_long_all,
    }
    for arm in arms:
        rs = {"S": [], "U": [], "short": []}
        lost_long, lost_short, better, worse, differs = set(), set(), 0, 0, False
        per_pair = {}
        for (c, s) in sorted(base_pairs):
            if (c, s) in dropped:
                continue
            base, run = final[("base", c, s)], final.get((arm, c, s))
            if run is None or base["stop"] != "found":
                continue
            if any(run.get(k) != base.get(k) for k in COUNTERS):
                differs = True
            if run["stop"] == "lost":
                r = LOST_R
                (lost_long if is_long[c] else lost_short).add(c)
            else:
                r = run["nodes"] / base["nodes"]
            per_pair[f"{c}:{s}"] = r
            if is_long[c]:
                rs[group_of[c]].append(r)
                better += r <= 0.95
                worse += r >= 1.05
            else:
                rs["short"].append(r)
        long_rs = rs["S"] + rs["U"]
        out["arms"][arm] = {
            "env": data["arms"][arm],
            "score": geomean(long_rs), "n": len(long_rs),
            "S": geomean(rs["S"]), "n_S": len(rs["S"]),
            "U": geomean(rs["U"]), "n_U": len(rs["U"]),
            "short": geomean(rs["short"]), "n_short": len(rs["short"]),
            "lost_cells": sorted(lost_long), "lost_short_cells": sorted(lost_short),
            "better": better, "worse": worse,
            "gate4_differs": differs, "r": per_pair,
        }
    return out


def passes(stats, bar):
    return (stats["score"] is not None and stats["score"] <= bar["score"]
            and stats["U"] is not None and stats["U"] <= bar["u"]
            and len(stats["lost_cells"]) <= bar["lost_cells"])


def main(argv=None):
    p = argparse.ArgumentParser()
    p.add_argument("--cells", nargs=2, required=True, metavar=("S", "U"))
    p.add_argument("--selection", required=True)
    p.add_argument("--confirmation")
    p.add_argument("--out", required=True)
    o = p.parse_args(argv)
    group_of = {}
    for name, path in zip(("S", "U"), o.cells):
        for c in json.loads(Path(path).read_text())["cells"]:
            group_of[c["id"]] = name
    sel_data, sel_final, sel_dropped = load(o.selection)
    is_long = long_cells(sel_data["_base_all"], group_of)
    sel = arm_stats(sel_data, sel_final, sel_dropped, group_of, is_long)
    for a in sel["arms"].values():
        a["pass"] = passes(a, SELECTION)
    out = {"long_cells": sorted(c for c, v in is_long.items() if v),
           "long_by_group": {g: sorted(c for c in is_long if is_long[c] and group_of[c] == g)
                             for g in ("S", "U")},
           "selection": sel,
           "gate4_pass": all(a["gate4_differs"] for a in sel["arms"].values()),
           "selection_passed": [a for a, s in sel["arms"].items() if s["pass"]]}
    if o.confirmation:
        con_data, con_final, con_dropped = load(o.confirmation)
        con = arm_stats(con_data, con_final, con_dropped, group_of, is_long)
        for a in con["arms"].values():
            a["pass"] = passes(a, CONFIRMATION)
        out["confirmation"] = con
        out["confirmed"] = [a for a in out["selection_passed"]
                            if a in con["arms"] and con["arms"][a]["pass"]]
    scores = [s["score"] for s in sel["arms"].values()]
    if out.get("confirmed"):
        verdict = "GO"
    elif not out["selection_passed"] and all(
            s is not None and FLAT[0] <= s <= FLAT[1] for s in scores):
        verdict = "FLAT"
    elif out["selection_passed"] and not o.confirmation:
        verdict = "PENDING-CONFIRMATION"
    else:
        verdict = "ROUGH"
    out["verdict"] = verdict
    Path(o.out).write_text(json.dumps(out, indent=1) + "\n")
    print(f"long cells: S {len(out['long_by_group']['S'])}, U {len(out['long_by_group']['U'])}")
    print(f"gate4 {out['gate4_pass']}  gate6 sel {sel['gate6']['pass']}")
    print("| Arm | Score | S | U | Short | Lost | Better/worse | Sel | Conf |")
    print("| --- | ---: | ---: | ---: | ---: | --- | --- | --- | --- |")
    f = lambda v: "-" if v is None else f"{v:.3f}"  # noqa: E731
    for arm, s in sel["arms"].items():
        c = out.get("confirmation", {}).get("arms", {}).get(arm)
        conf = "-" if c is None else f"{f(c['score'])} {'pass' if c['pass'] else 'fail'}"
        print(f"| {arm} | {f(s['score'])} | {f(s['S'])} | {f(s['U'])} | {f(s['short'])} | "
              f"{len(s['lost_cells'])} | {s['better']}/{s['worse']} | "
              f"{'pass' if s['pass'] else 'fail'} | {conf} |")
    print("verdict:", verdict)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
