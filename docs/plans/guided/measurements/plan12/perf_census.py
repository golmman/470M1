#!/usr/bin/env python3
"""Classify plan 12's profiles and attribute the per-node gap to provari.

Evidence helper for `guided` plan 12 (`G8`). It reads `time.json`,
`debug.json`, `profile.json`, `profiles/*.json` beside itself, classifies
cycles and instructions by symbol with plan 10's mapping, plus the new AVX2
kernel needles recorded in the plan, and writes `attribution.json`.

Each side and cell has a plain time per node and a profiled cycles count.
The sampled wall is `samples / 4000` (frequency sampling), so the categories
sum to the sampled part and `unsampled` is the kernel, start and stop part.
The reading is a difference, ours - provari's, not a share geomean, because
some categories are negative. Instructions give each category its IPC.

A symbol is matched after its generic arguments are stripped, so
`Dfpn<ModelGuide, &mut 470MI::app::log::Logger>::mid` is numbers, not the
guide or the app. First match wins.
"""

import json
import math
import statistics
from pathlib import Path

HERE = Path(__file__).resolve().parent
FREQUENCY = 4000
GUIDE = ["guide: first layer", "guide: transform", "guide: dense stacks",
         "guide: model step"]
ORDER = ["load/startup", "tablebases", *GUIDE, "child generation",
         "movegen legality", "numbers/iteration", "table probe/store",
         "proof/walk", "allocator/libc", "unattributed", "unsampled"]
LOAD = ["reader", "from_bytes", "::many", ">::parse", "::load", "from_text",
        "std::rt::", "clap", "toml::", "serde"]
TABLEBASES = ["syzygy", "tablebase"]
LIBC = ["memmove", "memcpy", "memset", "malloc", "calloc", "realloc", "free",
        "_int_", "__gi_", "alloc::", "raw_vec", "libc"]

# Plan 4's mapping (`plan4/census/apportion.json`), as plan 10 used it, plus
# the plan 12 rule: `avx2::dense::{first_layer,later_layers}` are the dense
# stacks and `avx2::layer::{products,list}` are the transform. `change_rows`
# is already first layer below. The mapping was fixed before any difference
# was computed.
OURS = [
    ("load/startup", LOAD),
    ("tablebases", TABLEBASES),
    ("guide: first layer", ["nnue::accumulator", "nnue::update", ">::refresh",
                            ">::update", "update_quiet", ">::follow",
                            ">::restart", "sum_threats", "change_rows",
                            "nnue::board", "nnue::threats", "nnue::rows",
                            "nnue::inputs", "refreshcache"]),
    ("guide: transform", ["transform_for", ">::transform", "nnue::transform",
                          "transformed>", "avx2::layer::products",
                          "avx2::layer::list"]),
    ("guide: dense stacks", ["output_for", "stacks::dot", "stacks::clipped",
                             "stacks::squared", "avx2::dense"]),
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

# Plan 5's `RULES`, with plan 10's guide split and its recorded changes.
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


def load(name):
    return json.loads((HERE / name).read_text())


def rows_of(data, cell, side):
    return [r for r in data["rows"] if r["id"] == cell and r["side"] == side]


def side_reading(cell, side, timing, profile, rules, repeats):
    """Plain time, per-category sampled time, IPC and per-repeat ranges."""
    plain = rows_of(timing, cell, side)
    prof = rows_of(profile, cell, side)
    plain_us = statistics.median(r["wall_s"] / r["nodes"] for r in plain) * 1e6
    prof_us = statistics.median(r["wall_s"] / r["nodes"] for r in prof) * 1e6
    cats_us = {k: [] for k in ORDER}
    cycle_cat = {k: 0 for k in ORDER}
    instr_cat = {k: 0 for k in ORDER}
    total_cycles = total_instr = samples = samples_instr = 0
    top_unattributed = []
    covered_shares = []
    for r in prof:
        table = load(f"profiles/{cell}-{side}-r{r['repeat']}.json")
        cycles = table["cycles"]
        covered = (table["samples"] / FREQUENCY) / r["wall_s"]
        covered_shares.append(covered)
        per = {k: 0 for k in ORDER}
        unattributed = []
        for row in table["symbols"]:
            label = category(rules, row["dso"], row["symbol"])
            per[label] += row["cycles:u"]["period"]
            cycle_cat[label] += row["cycles:u"]["period"]
            instr_cat[label] += row["instructions:u"]["period"]
            if label == "unattributed":
                unattributed.append(row)
        total_cycles += table["cycles"]
        total_instr += table["instructions"]
        samples += table["samples"]
        samples_instr += table["samples_instructions"]
        for label in per:
            cats_us[label].append(per[label] / cycles * covered * plain_us)
        cats_us["unsampled"].append((1 - covered) * plain_us)
        if r["repeat"] == 1:
            top_unattributed = sorted(
                unattributed, key=lambda x: -x["cycles:u"]["period"])[:8]
    us = {k: statistics.mean(v) for k, v in cats_us.items()}
    rng = {k: round(max(v) - min(v), 4) for k, v in cats_us.items()}
    n = total_cycles or 1
    # IPC is the category's own instructions / cycles: the summed event
    # periods, not their shares.
    ipc = {k: round(instr_cat[k] / cycle_cat[k], 3) if cycle_cat[k] else None
           for k in ORDER}
    return {
        "plain_walls_s": [r["wall_s"] for r in plain],
        "plain_nodes": [r["nodes"] for r in plain],
        "mate": [r["mate"] for r in plain],
        "us_per_node": round(plain_us, 4),
        "profiled_walls_s": [r["wall_s"] for r in prof],
        "profiled_us_per_node": round(prof_us, 4),
        "profiled_covered_shares": [round(x, 4) for x in covered_shares],
        "samples": samples, "samples_instructions": samples_instr,
        "us_per_node_by_category": {k: round(v, 4) for k, v in us.items()},
        "per_repeat_range_us_per_node": rng,
        "ipc": ipc,
        "cycles_per_node": round(total_cycles / (repeats * statistics.median(
            r["nodes"] for r in prof)), 1),
        "instructions_per_node": round(total_instr / (repeats * statistics.median(
            r["nodes"] for r in prof)), 1),
        "unattributed_of_sampled": round(
            cycle_cat["unattributed"] / n, 4) if n else 0,
        "top_unattributed": [
            {"symbol": x["symbol"][:160],
             "share": round(x["cycles:u"]["period"] / n, 4)}
            for x in top_unattributed],
    }


def main():
    timing, debug, profile = load("time.json"), load("debug.json"), load("profile.json")
    cells = timing["cells"]
    result = {"session": "guided plan 12", "status": "diagnostic; no row",
              "event": "cycles:u,instructions:u -F 4000, user space; "
                       "sampled wall = samples / 4000, so 'unsampled' is the "
                       "wall the samples do not cover",
              "us_per_node": "median over the plain repeats of wall / nodes; "
                             "category values are the mean over the profiled "
                             "repeats of share x covered x plain us/node",
              "cells": {}}
    for cell, spec in cells.items():
        entry = {"set": spec["set"], "sides": {}, "gates": {}}
        for side in ("ref", "cand"):
            rules = PROVARI if side == "ref" else OURS
            entry["sides"][side] = side_reading(
                cell, side, timing, profile, rules, timing["repeats"])
        ours, ref = entry["sides"]["cand"], entry["sides"]["ref"]
        gap = ours["us_per_node"] - ref["us_per_node"]
        diff = {k: round(ours["us_per_node_by_category"][k]
                         - ref["us_per_node_by_category"][k], 4) for k in ORDER}
        entry["gap_us_per_node"] = round(gap, 4)
        entry["time_per_node_ratio"] = round(
            ours["us_per_node"] / ref["us_per_node"], 4)
        entry["delta_by_category"] = diff
        entry["range_us_per_node"] = {
            k: max(ours["per_repeat_range_us_per_node"][k],
                   ref["per_repeat_range_us_per_node"][k]) for k in ORDER}
        dbg = {s: rows_of(debug, cell, s)[0] for s in ("ref", "cand")}
        p11 = spec["plan11"]
        gates = entry["gates"]
        gates["1_nodes_mate_as_plan11"] = {
            s: all(n == p11[s]["nodes"] for n in entry["sides"][s]["plain_nodes"])
            and all(m == p11[s]["mate"] for m in entry["sides"][s]["mate"])
            for s in ("ref", "cand")}
        gates["2_debug_same_tree"] = {
            s: dbg[s]["nodes"] == p11[s]["nodes"]
            and dbg[s]["mate"] == p11[s]["mate"] for s in ("ref", "cand")}
        gates["2_debug_wall_dev"] = {
            s: round(dbg[s]["wall_s"] / statistics.median(
                entry["sides"][s]["plain_walls_s"]) - 1, 4)
            for s in ("ref", "cand")}
        gates["2_profiled_wall_dev"] = {
            s: round(statistics.median(entry["sides"][s]["profiled_walls_s"])
                     / statistics.median(entry["sides"][s]["plain_walls_s"]) - 1,
                     4) for s in ("ref", "cand")}
        gates["2_samples_min"] = min(ref["samples"], ours["samples"])
        gates["2_unattributed_max"] = max(ref["unattributed_of_sampled"],
                                          ours["unattributed_of_sampled"])
        gates["3_plan11_ratio"] = p11["time_per_node"]
        gates["3_delta_vs_plan11"] = round(
            entry["time_per_node_ratio"] - p11["time_per_node"], 4)
        gates["3_gap_present"] = entry["time_per_node_ratio"] >= 1.02
        gates["4_unsampled"] = {
            s: entry["sides"][s]["us_per_node_by_category"]["unsampled"]
            for s in ("ref", "cand")}
        gates["4_unsampled_delta"] = round(
            gates["4_unsampled"]["cand"] - gates["4_unsampled"]["ref"], 4)
        result["cells"][cell] = entry

    names = list(cells)
    ranges = {k: max(result["cells"][c]["range_us_per_node"][k] for c in names)
              for k in ORDER}
    mean_delta = {k: round(statistics.mean(
        result["cells"][c]["delta_by_category"][k] for c in names), 4)
        for k in ORDER}
    same_sign = {k: len({result["cells"][c]["delta_by_category"][k] > 0
                         for c in names}) == 1 for k in ORDER}
    read = {k: bool(same_sign[k] and abs(mean_delta[k]) >= 0.02
                    and abs(mean_delta[k]) > ranges[k]) for k in ORDER}
    positive = sorted((k for k in ORDER
                       if read[k] and mean_delta[k] > 0
                       and k not in ("unattributed", "unsampled",
                                     "load/startup", "tablebases")),
                      key=lambda k: -mean_delta[k])
    if positive:
        top = [positive[0]]
        if len(positive) > 1 and mean_delta[positive[0]] - mean_delta[positive[1]] <= 0.01:
            top.append(positive[1])
        arms = []
        for k in top:
            if k == "guide: model step":
                arms.append("model step: line-level comparison with provari's "
                            "features and model::, then a bit-exact port")
            elif k == "numbers/iteration":
                arms.append("numbers/iteration: perf annotate of our hottest "
                            "dfpn functions against provari's before a lever")
            elif k in GUIDE:
                arms.append(f"{k}: find which kernel is off parity, then fix "
                            "it under the bit-exact kernel_tests")
            else:
                arms.append(f"{k}: profile its top functions against "
                            "provari's before a lever")
        decision = {"top": top, "arms": arms}
    else:
        decision = {"top": [], "arms": [
            "none read positive: the per-node road ends; the next plan takes "
            "the best-sized lever from sizing.json"]}
    result["noise_floor"] = {
        "mean_delta_us_per_node": mean_delta,
        "same_sign_on_all_cells": same_sign,
        "larger_per_repeat_range": ranges,
        "read": read,
    }
    result["decision"] = decision
    result["decision"]["excluded_from_decision"] = [
        "unattributed", "unsampled", "load/startup", "tablebases"]
    result["decision"]["note"] = (
        "a census share is not a lever, so the diagnostic categories above "
        "are not ranked even when their delta is read")
    (HERE / "attribution.json").write_text(json.dumps(result, indent=1) + "\n")

    print("| Category | " + " | ".join(f"`{c[:6]}`" for c in names) + " | mean Δ | read |")
    for k in ORDER:
        cols = []
        for c in names:
            e = result["cells"][c]
            o = e["sides"]["cand"]["us_per_node_by_category"][k]
            r = e["sides"]["ref"]["us_per_node_by_category"][k]
            cols.append(f"{o:.3f}/{r:.3f}/{e['delta_by_category'][k]:+.3f}")
        print(f"| {k} | " + " | ".join(cols)
              + f" | {mean_delta[k]:+.3f} | {read[k]} |")
    for c in names:
        e = result["cells"][c]
        print(c, "ratio", e["time_per_node_ratio"], "gap", e["gap_us_per_node"],
              json.dumps(e["gates"]))
    print(json.dumps({"ranges": ranges, "read": read, "decision": decision}))


if __name__ == "__main__":
    main()
