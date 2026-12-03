#!/usr/bin/env python3
"""Reconcile plan 13's line-table profiles and `core` stat runs.

Reads `time.json`, `debug.json`, `profile.json`, `profiles/*.json` and
`stat.json` beside itself; writes `reconcile.json`. The aligned unit is our
`mid` + `step` against provari's `mid` + `children` + `features`; the cycle
gap outside it is the total gap less the aligned units. Source files are the
innermost addr2line inline frame, so a function inlined from another file
keeps its origin file.
"""

import json
import statistics
from pathlib import Path

HERE = Path(__file__).resolve().parent
FREQUENCY = 4000
SIDES = ("ref", "cand")

# One group per named symbol set the plan asks to split. First match wins.
OURS = [
    ("mid", [">>::mid"]),
    ("step", ["guide>::step", "model_guide::step"]),
    ("child generation", ["pseudo_legal", "child_effect", "position>::play",
                          "atomic_470m1::board", "atomic_movegen::"]),
    ("legality", ["mover>::legal", "gives_check", "mover>::exposes",
                  "attackers_to"]),
]
PROVARI = [
    ("mid", ["::mid"]),
    ("children", ["::children", "::open_group"]),
    ("features", ["::features"]),
]


def load(name):
    return json.loads((HERE / name).read_text())


def rows_of(data, cell, side):
    return [r for r in data["rows"] if r["id"] == cell and r["side"] == side]


def group(rules, symbol):
    key = symbol.lower()
    for label, needles in rules:
        if any(needle in key for needle in needles):
            return label
    return None


def side_reading(cell, side, profile, repeats):
    rows = rows_of(profile, cell, side)
    nodes = statistics.median(r["nodes"] for r in rows)
    tables = [load(f"profiles/{cell}-{side}-r{r['repeat']}.json")
              for r in rows]
    cycles = sum(t["cycles"] for t in tables)
    instructions = sum(t["instructions"] for t in tables)
    samples = sum(t["samples"] for t in tables)
    symbols = {}
    files = {}
    for t in tables:
        for row in t["symbols"]:
            key = (row["dso"], row["symbol"])
            entry = symbols.setdefault(key, {"cycles": 0, "instructions": 0,
                                             "samples": 0})
            entry["cycles"] += row["cycles:u"]["period"]
            entry["instructions"] += row["instructions:u"]["period"]
            entry["samples"] += row["cycles:u"]["samples"]
        for row in t["source"]:
            key = (row["file"], row["symbol"])
            entry = files.setdefault(key, {"cycles": 0, "instructions": 0,
                                           "samples": 0})
            entry["cycles"] += row["cycles:u"]["period"]
            entry["instructions"] += row["instructions:u"]["period"]
            entry["samples"] += row["cycles:u"]["samples"]
    denom = repeats * nodes
    rules = PROVARI if side == "ref" else OURS
    groups = {label: {"cycles": 0, "instructions": 0, "samples": 0,
                      "by_file": {}}
              for label, _ in rules}
    resolved = unresolved = 0
    for (file, symbol), entry in files.items():
        label = group(rules, symbol)
        if label is None:
            continue
        groups[label]["cycles"] += entry["cycles"]
        groups[label]["instructions"] += entry["instructions"]
        groups[label]["samples"] += entry["samples"]
        by_file = groups[label]["by_file"].setdefault(
            file, {"cycles": 0, "instructions": 0, "samples": 0})
        by_file["cycles"] += entry["cycles"]
        by_file["instructions"] += entry["instructions"]
        by_file["samples"] += entry["samples"]
        if file == "[unknown]":
            unresolved += entry["samples"]
        else:
            resolved += entry["samples"]
    for label in groups:
        for by_file in groups[label]["by_file"].values():
            by_file["cycles_per_node"] = round(by_file["cycles"] / denom, 1)
            by_file["instructions_per_node"] = round(
                by_file["instructions"] / denom, 1)
        groups[label]["cycles_per_node"] = round(
            groups[label]["cycles"] / denom, 1)
        groups[label]["instructions_per_node"] = round(
            groups[label]["instructions"] / denom, 1)
        groups[label]["by_file"] = dict(sorted(
            groups[label]["by_file"].items(),
            key=lambda kv: -kv[1]["cycles"]))
    aligned_labels = (("mid", "step") if side == "cand"
                      else ("mid", "children", "features"))
    outside = {}
    for (file, symbol), entry in files.items():
        if group(rules, symbol) in aligned_labels:
            continue
        outside[file] = outside.get(file, 0) + entry["cycles"]
    own = "/tmp/470M1-plan13/debug/crates/atomic-470m1/src"
    outside_own = {file: value for file, value in outside.items()
                   if own in file or "atomic-movegen" in file}
    outside_top = [{"file": file.replace(own + "/", ""),
                    "cycles_per_node": round(value / denom, 1)}
                   for file, value in sorted(outside_own.items(),
                                             key=lambda kv: -kv[1])[:10]]
    outside = {file: round(value / denom, 1)
               for file, value in outside.items() if file != "[unknown]"}
    return {
        "nodes": nodes,
        "cycles": cycles,
        "instructions": instructions,
        "samples": samples,
        "cycles_per_node": round(cycles / denom, 1),
        "instructions_per_node": round(instructions / denom, 1),
        "samples_per_node": round(samples / denom, 4),
        "named_symbols": groups,
        "named_resolution": {
            "resolved_samples": resolved,
            "unresolved_samples": unresolved,
            "resolved_share": round(resolved / max(resolved + unresolved, 1), 4),
        },
        "cycles_per_node_by_file": outside,
        "outside_aligned_top_files": outside_top,
        "top_symbols": [
            {"symbol": symbol, "dso": dso,
             "cycles_per_node": round(entry["cycles"] / denom, 1),
             "instructions_per_node": round(entry["instructions"] / denom, 1),
             "share": round(entry["cycles"] / cycles, 4)}
            for (dso, symbol), entry in sorted(
                symbols.items(), key=lambda kv: -kv[1]["cycles"])[:12]],
    }


def stat_reading(cell, stat, repeats):
    result = {}
    for side in SIDES:
        rows = rows_of(stat, cell, side)
        nodes = statistics.median(r["nodes"] for r in rows)
        result[side] = {
            event: round(statistics.median(r["counts"][event] for r in rows)
                         / nodes, 3)
            for event in rows[0]["counts"]}
        result[side]["nodes"] = nodes
    return result


def main():
    time_data, debug, profile, stat = (load("time.json"), load("debug.json"),
                                       load("profile.json"), load("stat.json"))
    repeats = profile["repeats"]
    cells = profile["cells"]
    result = {
        "session": "guided plan 13",
        "status": "diagnostic; no row",
        "unit": "ours mid+step against provari mid+children+features",
        "provari_source": "children calls step at src/dfpn/atomic.rs:528 and "
                          "step calls model.predict at :610; neither step nor "
                          "predict has a profile symbol, so their work sits in "
                          "children",
        "event": "cycles:u,instructions:u -F 4000, user space; "
                 "source = innermost addr2line inline frame",
        "cells": {},
    }
    for cell in cells:
        ref = side_reading(cell, "ref", profile, repeats)
        cand = side_reading(cell, "cand", profile, repeats)
        gap = cand["cycles_per_node"] - ref["cycles_per_node"]
        aligned = {
            "ref": sum(ref["named_symbols"][label]["cycles_per_node"]
                       for label in ("mid", "children", "features")),
            "cand": sum(cand["named_symbols"][label]["cycles_per_node"]
                        for label in ("mid", "step")),
        }
        aligned_gap = aligned["cand"] - aligned["ref"]
        outside = {
            "ref": ref["cycles_per_node"] - aligned["ref"],
            "cand": cand["cycles_per_node"] - aligned["cand"],
        }
        ins_gap = (cand["instructions_per_node"]
                   - ref["instructions_per_node"])
        ins_aligned = sum(cand["named_symbols"][label]["instructions_per_node"]
                          for label in ("mid", "step"))
        ins_aligned_ref = sum(
            ref["named_symbols"][label]["instructions_per_node"]
            for label in ("mid", "children", "features"))
        result["cells"][cell] = {
            "sides": {"ref": ref, "cand": cand},
            "cycle_gap_per_node": round(gap, 1),
            "aligned_unit": {
                "ref_cycles_per_node": round(aligned["ref"], 1),
                "cand_cycles_per_node": round(aligned["cand"], 1),
                "cycle_gap_per_node": round(aligned_gap, 1),
                "share_of_gap": round(aligned_gap / gap, 4) if gap else None,
                "ref_instructions_per_node": round(ins_aligned_ref, 1),
                "cand_instructions_per_node": round(ins_aligned, 1),
                "instructions_gap_per_node": round(ins_aligned - ins_aligned_ref, 1),
            },
            "outside_aligned_unit": {
                "ref_cycles_per_node": round(outside["ref"], 1),
                "cand_cycles_per_node": round(outside["cand"], 1),
                "cycle_gap_per_node": round(outside["cand"] - outside["ref"], 1),
                "instructions_gap_per_node": round(
                    ins_gap - (ins_aligned - ins_aligned_ref), 1),
            },
            "samples": {"ref": ref["samples"], "cand": cand["samples"]},
        }
    result["stat_core"] = stat_reading("core", stat, stat["repeats"])
    result["gates"] = {
        "samples_min": min(
            side["samples"] for c in cells
            for side in result["cells"][c]["sides"].values()),
        "named_resolution_min": min(
            side["named_resolution"]["resolved_share"] for c in cells
            for side in result["cells"][c]["sides"].values()),
        "debug_same_tree": all(
            row["nodes"] == CELL_NODES[row["id"]][row["side"]]
            for row in debug["rows"] if row["id"] in CELL_NODES),
    }
    (HERE / "reconcile.json").write_text(json.dumps(result, indent=1) + "\n")
    for cell in cells:
        entry = result["cells"][cell]
        print(cell, "gap", entry["cycle_gap_per_node"],
              "aligned", entry["aligned_unit"]["cycle_gap_per_node"],
              "outside", entry["outside_aligned_unit"]["cycle_gap_per_node"],
              "instr gap",
              entry["sides"]["cand"]["instructions_per_node"]
              - entry["sides"]["ref"]["instructions_per_node"])


# Plan 12's tree for the two cells; a mismatch is gate 1's concern, here only
# the tree-identity check for the line-table builds.
CELL_NODES = {
    "18985b7b1ff9": {"ref": 1232246, "cand": 1295847},
    "core": {"ref": 325545, "cand": 304690},
}

if __name__ == "__main__":
    main()
