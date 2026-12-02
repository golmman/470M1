#!/usr/bin/env python3
"""Classify plan 10's profiles and attribute the per-node gap to provari.

Evidence helper for `guided` plan 10 (`G8`). It reads `time.json`,
`debug.json`, `profile.json`, `stat.json` and `profiles/*.json` beside
itself, classifies self time by symbol with plan 4's mapping (ours) and
plan 5's `RULES` (provari), each preceded by `load/startup` and
`tablebases`, and writes `attribution.json`. It prints the README table.

A symbol is matched after its generic arguments are stripped, so
`Dfpn<ModelGuide, &mut 470MI::app::log::Logger>::mid` is search, not the
guide or the app. First match wins.
"""

import json
import math
import statistics
from pathlib import Path

HERE = Path(__file__).resolve().parent
GUIDE = ["guide: first layer", "guide: transform", "guide: dense stacks",
         "guide: model step"]
ORDER = ["load/startup", "tablebases", *GUIDE, "child generation",
         "movegen legality", "numbers/iteration", "table probe/store",
         "proof/walk", "allocator/libc", "unattributed", "unsampled"]
LOAD = ["reader", "from_bytes", "::many", ">::parse", "::load", "from_text",
        "std::rt::", "clap", "toml::", "serde"]
TABLEBASES = ["syzygy", "tablebase"]
# A cell the candidate does not finish at the cap on this host: its full
# tree, from `tree-check.json` (a 30 s run, the same nodes and mate as plan 9).
FULL_TREE = {"1afa6ba696a7": json.loads(
    (HERE / "tree-check.json").read_text())["result"]["nodes"]}
LIBC = ["memmove", "memcpy", "memset", "malloc", "calloc", "realloc", "free",
        "_int_", "__gi_", "alloc::", "raw_vec", "libc"]

# Plan 4's mapping (`plan4/census/apportion.json`), written as needles.
# Legality names come before generation's file rules so that `Mover::legal`
# is legality and `moves::` otherwise generation, as plan 4 charged them.
OURS = [
    ("load/startup", LOAD),
    ("tablebases", TABLEBASES),
    ("guide: first layer", ["nnue::accumulator", "nnue::update", ">::refresh",
                            ">::update", "update_quiet", ">::follow",
                            ">::restart", "sum_threats", "change_rows",
                            "nnue::board", "nnue::threats", "nnue::rows",
                            "nnue::inputs", "refreshcache"]),
    ("guide: transform", ["transform_for", ">::transform", "nnue::transform",
                          "transformed>"]),
    ("guide: dense stacks", ["output_for", "stacks::dot", "stacks::clipped",
                             "stacks::squared"]),
    ("guide: model step", ["model_guide", "modelguide", "guide::model",
                           "logf", "powf", "expf"]),
    ("movegen legality", ["mover>::legal", "legal_in", "gives_check",
                          "mover>::exposes", "attackers_to", "moves::check"]),
    ("child generation", ["pseudo_legal", "position>::play", "child_effect",
                          "blast_casualties", "populate_state", "child_view",
                          "positionview>::checkers", "dfpn::expand",
                          "atomic_470m1::moves", "atomic_470m1::board",
                          "atomic_470m1::types", "atomic_movegen"]),
    ("proof/walk", ["atomic_470m1::proofs", "record_proof", "keep_attacker",
                    "replay_threat"]),
    ("table probe/store", ["atomic_470m1::table", "dfpn::memory", "prefetch",
                           "dfpn>::store", "grow_exact"]),
    ("numbers/iteration", ["atomic_470m1::dfpn", "roundf"]),
    ("allocator/libc", LIBC),
]

# Plan 5's `RULES` (`plan5/reference-census/reference_census.py`), with the
# guide split into plan 4's four parts. Changes, each recorded in the README:
# `::store` is table (plan 4 charges `Dfpn::store` there; plan 5's
# translation put it in numbers), `roundf` is numbers (`numbers::round`),
# `provari::format::` is proof/walk (its end-of-run proof walk).
PROVARI = [
    ("load/startup", LOAD),
    ("tablebases", TABLEBASES),
    ("guide: first layer", ["change_rows", "sum_threats", "::follow",
                            "restart_piece", ">::restart", ">::refresh",
                            ">::update", "update_quiet", "sfnnv20::board",
                            "sfnnv20::threat", "sfnnv20::pairs",
                            "sfnnv20::piece_square", "sfnnv20::squares",
                            "refreshcache", "accumulator"]),
    ("guide: transform", ["transform_for", ">::transform", "products",
                          ">::list", "avx2::list", "transformed"]),
    ("guide: dense stacks", ["output_for", "output_from", "first_layer",
                             "later_layers", "sfnnv20::dot", "activations",
                             "clipped", "squared"]),
    ("guide: model step", ["model::", "dfpn>::features", "logf", "powf",
                           "expf"]),
    ("movegen legality", ["position>::legal", "::legal_in", "gives_check",
                          "::exposes", "attackers_to", "checked_after",
                          "attacks::attacks", "queen_attacks", "king_attacked"]),
    ("child generation", ["pseudo_legal", "::plain", "::material", "::threats",
                          "::connectable", "mover>::new", "position>::play",
                          "::effect", "pawn_moves_to", "replies", "blast",
                          "exploding_capture", "::children", "open_group"]),
    ("proof/walk", ["proofs::", "record_proof", "keep_attacker",
                    "replay_threat", "add_proof", "provari::format::"]),
    ("table probe/store", ["provari::table::", "prefetch_child", "dfpn>::store"]),
    ("numbers/iteration", ["::evaluate", "read_filter", "on_line", "simulate",
                           "::mid", "::exposed", "::recomputed", "::solve",
                           "::record", "::scale", "::mated", "defence",
                           "proven", "::scored", "roundf"]),
    ("allocator/libc", LIBC),
]


def head(symbol):
    """The symbol without generic arguments: `a::B<X<Y>>::f` -> `a::B::f`."""
    out, depth, i = [], 0, 0
    while i < len(symbol):
        c = symbol[i]
        prev = out[-1] if out else ""
        if depth == 0 and c == "<" and (prev.isalnum() or prev == "_"
                                        or "".join(out[-2:]) == "::"):
            depth = 1
            if "".join(out[-2:]) == "::":
                del out[-2:]
        elif depth and c == "<":
            depth += 1
        elif depth and c == ">" and symbol[i - 1] != "-":
            depth -= 1
        elif depth == 0:
            out.append(c)
        i += 1
    return "".join(out).lower()


def category(rules, dso, symbol):
    key = head(symbol)
    if key == "main" or key.endswith("::main") or "470mi::app::" in key \
            or "ld-linux" in dso or key.startswith("_dl_"):
        return "load/startup"
    for label, needles in rules:
        if any(needle in key for needle in needles):
            return label
    return "unattributed"


def geomean(values):
    return math.exp(sum(math.log(v) for v in values) / len(values))


def load(name):
    return json.loads((HERE / name).read_text())


def rows_of(data, cell, side):
    return [r for r in data["rows"] if r["id"] == cell and r["side"] == side]


def main():
    timing, debug, profile = load("time.json"), load("debug.json"), load("profile.json")
    stat = load("stat.json")
    cells = timing["cells"]
    result = {"session": "guided plan 10", "status": "diagnostic; no row",
              "event": "cpu-clock -F 4000, user space; shares are of the "
                       "summed profiled walls, so 'unsampled' is the wall "
                       "the samples do not cover",
              "us_per_node": "median over the plain repeats of wall / nodes",
              "cells": {}}
    for cell, spec in cells.items():
        entry = {"set": spec["set"], "sides": {}, "gates": {}}
        for side in ("ref", "cand"):
            rules = PROVARI if side == "ref" else OURS
            plain = rows_of(timing, cell, side)
            prof = rows_of(profile, cell, side)
            dbg = rows_of(debug, cell, side)
            table = json.loads((HERE / "profiles" / f"{cell}-{side}.json").read_text())
            walls = [r["wall_s"] for r in plain]
            us = statistics.median(r["wall_s"] / r["nodes"] for r in plain) * 1e6
            pwall = sum(r["wall_s"] for r in prof)
            cats, top_unattributed = {k: 0 for k in ORDER}, []
            for row in table["symbols"]:
                label = category(rules, row["dso"], row["symbol"])
                cats[label] += row["period_ns"]
                if label == "unattributed":
                    top_unattributed.append(row)
            sampled = sum(cats.values())
            cats["unsampled"] = pwall * 1e9 - sampled
            shares = {k: v / (pwall * 1e9) for k, v in cats.items()}
            st = rows_of(stat, cell, side)[0]
            counters = st["counters"]
            nodes_stat = st["nodes"]
            entry["sides"][side] = {
                "plain_walls_s": walls,
                "plain_nodes": [r["nodes"] for r in plain],
                "mate": [r["mate"] for r in plain],
                "us_per_node": round(us, 4),
                "profiled_walls_s": [r["wall_s"] for r in prof],
                "profiled_ms": [r["ms"] for r in prof],
                "debug_wall_s": dbg[0]["wall_s"], "debug_nodes": dbg[0]["nodes"],
                "debug_mate": dbg[0]["mate"],
                "samples": table["samples"],
                "sampled_share": round(sampled / (pwall * 1e9), 4),
                "sys_s": [r["sys_s"] for r in prof],
                "shares": {k: round(v, 4) for k, v in shares.items()},
                "us_per_node_by_category": {k: round(v * us, 4)
                                            for k, v in shares.items()},
                "unattributed_of_sampled": round(cats["unattributed"] / sampled, 4),
                "top_unattributed": [
                    {"symbol": r["symbol"][:160], "share": round(r["period_ns"] / sampled, 4)}
                    for r in top_unattributed[:8]],
                "counters": {
                    "instructions_per_node": round(counters["instructions:u"] / nodes_stat),
                    "cycles_per_node": round(counters["cycles:u"] / nodes_stat),
                    "ipc": round(counters["instructions:u"] / counters["cycles:u"], 3),
                    "ghz": round(counters["cycles:u"] / (counters["task-clock:u"] * 1e6), 3),
                },
            }
        ours, ref = entry["sides"]["cand"], entry["sides"]["ref"]
        gap = ours["us_per_node"] - ref["us_per_node"]
        by = {k: round(ours["us_per_node_by_category"][k]
                       - ref["us_per_node_by_category"][k], 4) for k in ORDER}
        entry["gap_us_per_node"] = round(gap, 4)
        entry["time_per_node_ratio"] = round(ours["us_per_node"] / ref["us_per_node"], 4)
        entry["gap_by_category"] = by
        entry["gap_share"] = {k: round(v / gap, 4) for k, v in by.items()}
        entry["guide_gap_share"] = round(sum(by[k] for k in GUIDE) / gap, 4)
        entry["non_guide_gap_share"] = round(1 - entry["guide_gap_share"], 4)
        entry["instructions_per_node_ratio"] = round(
            ours["counters"]["instructions_per_node"]
            / ref["counters"]["instructions_per_node"], 4)
        # Arithmetic, not a row: our time per node with the guide gap removed,
        # and that times the node ratio as an implied factor on this cell.
        parity = (gap - sum(by[k] for k in GUIDE)) / ref["us_per_node"] + 1
        entry["if_guide_parity"] = {
            "time_per_node_ratio": round(parity, 4),
            "node_ratio": round(FULL_TREE.get(cell, statistics.median(ours["plain_nodes"]))
                                / statistics.median(ref["plain_nodes"]), 4),
        }
        entry["if_guide_parity"]["implied_factor"] = round(
            parity * entry["if_guide_parity"]["node_ratio"], 4)
        censored = any(r is None for r in ours["mate"])
        plan9 = spec["plan9"]
        gates = entry["gates"]
        gates["1_nodes_mate_as_plan9"] = {
            s: all(n == plan9[s]["nodes"] for n in entry["sides"][s]["plain_nodes"])
            and all(m == plan9[s]["mate"] for m in entry["sides"][s]["mate"])
            for s in ("ref", "cand")}
        gates["1_censored_at_cap"] = censored
        gates["2_debug_same_tree"] = all(
            (entry["sides"][s]["debug_nodes"] in entry["sides"][s]["plain_nodes"]
             and entry["sides"][s]["debug_mate"] == entry["sides"][s]["mate"][0])
            or censored and s == "cand" for s in ("ref", "cand"))
        gates["2_debug_wall_dev"] = {
            s: round(entry["sides"][s]["debug_wall_s"]
                     / statistics.median(entry["sides"][s]["plain_walls_s"]) - 1, 4)
            for s in ("ref", "cand")}
        gates["2_profiled_wall_dev"] = {
            s: round(statistics.median(entry["sides"][s]["profiled_walls_s"])
                     / statistics.median(entry["sides"][s]["plain_walls_s"]) - 1, 4)
            for s in ("ref", "cand")}
        gates["2_samples_min"] = min(ref["samples"], ours["samples"])
        gates["2_unattributed_max"] = max(ref["unattributed_of_sampled"],
                                          ours["unattributed_of_sampled"])
        gates["3_plan9_ratio"] = plan9["time_per_node"]
        gates["3_delta_vs_plan9"] = round(entry["time_per_node_ratio"]
                                          - plan9["time_per_node"], 4)
        gates["3_gap_present"] = entry["time_per_node_ratio"] >= 1.15
        gates["4_unsampled"] = {s: entry["sides"][s]["shares"]["unsampled"]
                                for s in ("ref", "cand")}
        result["cells"][cell] = entry

    def decision(names):
        def mean(values):
            if all(v > 0 for v in values):
                return {"geomean": round(geomean(values), 4)}
            return {"mean": round(statistics.mean(values), 4),
                    "note": "a cell <= 0: arithmetic mean"}

        block = {k: mean([result["cells"][c][k] for c in names])
                 for k in ("guide_gap_share", "non_guide_gap_share")}
        guide, non = (next(iter(block[k].values())) for k in block)
        per = {k: mean([result["cells"][c]["gap_share"][k] for c in names])
               for k in ORDER}
        arm = ("guide: port the SIMD kernels" if guide >= 0.6 else
               "non-guide: profile that category" if non >= 0.6 else
               "split: ask the owner")
        return {"cells": names, "guide_share": block["guide_gap_share"],
                "non_guide_share": block["non_guide_gap_share"], "by_category": per,
                "arm": arm}

    names = list(cells)
    result["decision"] = decision(names)
    result["if_guide_parity_geomean"] = round(geomean(
        [result["cells"][c]["if_guide_parity"]["implied_factor"] for c in names]), 4)
    result["decision_uncensored"] = decision(
        [c for c in names if not result["cells"][c]["gates"]["1_censored_at_cap"]])
    v3 = HERE / "time-x86-64-v3.json"
    if v3.exists():
        # Diagnostic outside the plan: the same portable code compiled with
        # `-C target-cpu=x86-64-v3` (AVX2), timed interleaved with provari.
        data = json.loads(v3.read_text())
        out = {"build": "RUSTFLAGS='-C target-cpu=x86-64-v3' cargo build "
                        "--release --features bundled-data", "cells": {}}
        for cell in data["cells"]:
            ref_w = statistics.median(r["wall_s"] for r in rows_of(data, cell, "ref"))
            v3_rows = rows_of(data, cell, "cand")
            v3_w = statistics.median(r["wall_s"] for r in v3_rows)
            plain_w = statistics.median(result["cells"][cell]["sides"]["cand"]["plain_walls_s"])
            plan10_ref = statistics.median(result["cells"][cell]["sides"]["ref"]["plain_walls_s"])
            out["cells"][cell] = {
                "same_nodes_and_mate": all(
                    r["nodes"] == cells[cell]["plan9"]["cand"]["nodes"]
                    and r["mate"] == cells[cell]["plan9"]["cand"]["mate"] for r in v3_rows),
                "ref_wall_s": ref_w, "v3_wall_s": v3_w, "plain_wall_s": plain_w,
                "v3_factor": round(v3_w / ref_w, 4),
                "plain_factor": round(plain_w / plan10_ref, 4),
                "gap_closed": round(1 - (v3_w - ref_w) / (plain_w - plan10_ref), 4),
            }
        out["v3_factor_geomean"] = round(geomean([v["v3_factor"] for v in out["cells"].values()]), 4)
        out["plain_factor_geomean"] = round(geomean([v["plain_factor"] for v in out["cells"].values()]), 4)
        result["x86_64_v3"] = out
    (HERE / "attribution.json").write_text(json.dumps(result, indent=1) + "\n")

    print("| Category | " + " | ".join(f"`{c[:6]}` ours / ref / gap" for c in names) + " |")
    for k in ORDER:
        cols = []
        for c in names:
            e = result["cells"][c]
            o = e["sides"]["cand"]["us_per_node_by_category"][k]
            r = e["sides"]["ref"]["us_per_node_by_category"][k]
            cols.append(f"{o:.3f} / {r:.3f} / {100 * e['gap_share'][k]:.0f}%")
        print(f"| {k} | " + " | ".join(cols) + " |")
    for c in names:
        e = result["cells"][c]
        print(c, "ratio", e["time_per_node_ratio"], "gap", e["gap_us_per_node"],
              "guide", e["guide_gap_share"], "Ir/node ratio",
              e["instructions_per_node_ratio"], json.dumps(e["gates"]))
    print(json.dumps(result["decision"]), json.dumps(result["decision_uncensored"]))


if __name__ == "__main__":
    main()
