#!/usr/bin/env python3
"""Plan 13's arm ledger: instructions per node and the keep rule.

Reads `arms-r1.json` and `arms-r2.json` (three repeats per side and cell)
and writes `instructions.json`. The baseline is the plain `git archive HEAD`
build; `r1` adds the per-role material sum; `r2` adds the mover's cached
in-check flag. The rule: on `core` the candidate repeats must all be below
the baseline repeats and the mean must fall at least 0.2%; no other cell
may rise. The incremental reading of `r2` against `r1` is recorded beside
the pre-registered cumulative one.
"""

import json
import statistics
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASELINE = "/tmp/470M1-plan13/plain/target/release/470MI"
R1 = "/tmp/470M1-plan13/r1/target/release/470MI"
R2 = "/tmp/470M1-plan13/r2/target/release/470MI"


def per_node(rows, side):
    return [r["counts"]["instructions:u"] / r["nodes"]
            for r in rows if r["side"] == side]


def read(name, cell):
    data = json.loads((HERE / name).read_text())
    rows = [r for r in data["rows"] if r["id"] == cell]
    return {
        "base": per_node(rows, "base"),
        "cand": per_node(rows, "cand"),
    }


def compare(base, cand):
    mean = lambda xs: statistics.mean(xs)
    return {
        "delta_percent": round((mean(cand) / mean(base) - 1) * 100, 4),
        "all_candidate_below_all_baseline": max(cand) < min(base),
        "candidate_mean": round(mean(cand), 1),
        "baseline_mean": round(mean(base), 1),
    }


def main():
    cells = json.loads((HERE / "arms-r1.json").read_text())["cells"]
    result = {
        "session": "guided plan 13",
        "event": "perf stat -e instructions:u, user space, one process at a "
                 "time, three repeats per side and cell",
        "baseline": {"path": BASELINE,
                     "sha256": "5ce0d3969801caba0fecba4494b6c415ce6bc4069b413fbb862fcff1afcd6c9b"},
        "arms": {
            "r1": {"path": R1,
                   "sha256": "82f05d63d920533caaab94c64946de6bef102f7a34fad7959694a10d87e1c538",
                   "change": "eval::material sums per-role counts"},
            "r2": {"path": R2,
                   "sha256": "cd349332becf5ca4df57bdb9b633ffb78adac0d7785e3e9e043569a99b7fb7ca",
                   "change": "Mover caches in_check; features and mid read it"},
        },
        "cells": {},
        "keep_rule": "core mean falls >= 0.2% with every candidate repeat "
                     "below every baseline repeat, and no other cell rises",
    }
    keep_r1 = keep_r2 = True
    for cell in cells:
        r1 = read("arms-r1.json", cell)
        r2 = read("arms-r2.json", cell)
        entry = {
            "baseline": [round(x, 1) for x in r1["base"]],
            "r1": [round(x, 1) for x in r1["cand"]],
            "r2": [round(x, 1) for x in r2["cand"]],
            "r1_vs_baseline": compare(r1["base"], r1["cand"]),
            "r2_vs_baseline": compare(r1["base"], r2["cand"]),
            "r2_vs_r1": compare(r1["cand"], r2["cand"]),
        }
        r1_keep = (entry["r1_vs_baseline"]["all_candidate_below_all_baseline"]
                   and entry["r1_vs_baseline"]["delta_percent"] <= -0.2)
        r2_keep = (entry["r2_vs_baseline"]["all_candidate_below_all_baseline"]
                   and entry["r2_vs_baseline"]["delta_percent"] <= -0.2)
        if cell == "core":
            keep_r1 &= r1_keep
            keep_r2 &= r2_keep
        else:
            keep_r1 &= entry["r1_vs_baseline"]["delta_percent"] <= 0
            keep_r2 &= entry["r2_vs_baseline"]["delta_percent"] <= 0
        entry["r1_kept_by_rule"] = r1_keep
        entry["r2_kept_by_rule"] = r2_keep
        result["cells"][cell] = entry
    result["decision"] = {"r1": "keep" if keep_r1 else "revert",
                          "r2": "keep" if keep_r2 else "revert",
                          "r2_incremental_on_core_percent":
                              result["cells"]["core"]["r2_vs_r1"]["delta_percent"],
                          "r2_incremental_note":
                              "below the 0.2% bar on its own, but the "
                              "pre-registered comparison is the cumulative "
                              "build against the baseline"}
    (HERE / "instructions.json").write_text(json.dumps(result, indent=1) + "\n")
    for cell, entry in result["cells"].items():
        print(cell,
              "r1", entry["r1_vs_baseline"]["delta_percent"],
              "r2", entry["r2_vs_baseline"]["delta_percent"],
              "r2 vs r1", entry["r2_vs_r1"]["delta_percent"])
    print(result["decision"])


if __name__ == "__main__":
    main()
