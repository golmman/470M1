#!/usr/bin/env python3
"""solo plan1 sizing: the 20-cell single-thread score per lever and combined.

One-off for plan 1's step 6 (no tool fits: the levers and their bases are
this plan's). Reads, beside itself: `decompose.json` (the session's
goal-strong row, per cell walls and nodes), `profile/table.json`
(`bench/profile.py report`: F per side and us/node per area on the 12 long
cells), `startup/arms.json` (`bench/ab.py` start-up arms on e026f93c8241)
and `census-all.json` (`bench/census.py --threshold 0`).

Model, per cell c: our wall = F + n * P, with F our median wall on the
fixed cell and P = (wall - F) / n; provari's walls are the session's and
never change. A lever changes F, n or P:

- area a at parity: on a long cell P -= delta_a(c) (ours - provari,
  us/node); elsewhere P *= 1 - f_a, f_a the long cells' mean of
  delta_a(c) / P(c);
- longer-class nodes at parity: on a census `longer` cell whose node ratio
  is above 1, n = provari's n, P held;
- network parse removed: F -= our guide area's sampled time on the fixed
  cell (`profile/table.json` `fixed_area_s`) minus its 161 nodes at the
  long cells' mean guide us/node: the CPU our start-up spends in `guide/`
  (reading the network), bounded by the arms' guide set-up
  (ours - ours-hand).

Score = geomean over the 20 cells of our modelled wall / provari's wall.
Combined applies the counted levers together; "half" applies half of each
change. Diagnostics: P at parity on the cells of 0.2 s or more, node parity
both ways, F at provari's F, the arms' guide set-up beyond provari's
((ours - ours-hand) - (m1 - h1)) and removed entirely.
"""

import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
COUNTED_AREAS = ("rules", "guide")


def load(name):
    return json.loads((HERE / name).read_text())


def geomean(values):
    return math.exp(sum(math.log(v) for v in values) / len(values))


def main():
    cells = load("decompose.json")["cells"]
    table = load("profile/table.json")
    arms = load("startup/arms.json")["cells"]["e026f93c8241"]["sides"]
    census = {c["id"]: c for c in load("census-all.json")["cells"]}
    f_ref = table["floor"]["ref"]["F_s"]
    f_cand = table["floor"]["cand"]["F_s"]
    wall = {n: s["median_wall_s"] for n, s in arms.items()}
    guide_setup = {"ours": wall["ours"] - wall["ours-hand"],
                   "provari": wall["m1"] - wall["h1"]}
    d_guide = guide_setup["ours"] - guide_setup["provari"]
    long = table["cells"]
    guide_us = sum(long[i]["cand"]["areas_us"]["guide"] for i in long) / len(long)
    d_parse = table["fixed_area_s"]["cand"]["guide"] - 161 * guide_us * 1e-6

    base = {}
    for c in cells:
        n = c["cand_nodes"]
        base[c["id"]] = {"ref": c["ref_wall_s"], "n": n, "n_ref": c["ref_nodes"],
                         "P": (c["cand_wall_s"] - f_cand) / n,
                         "P_ref": (c["ref_wall_s"] - f_ref) / c["ref_nodes"],
                         "wall": c["cand_wall_s"], "band": c["band"]}

    def frac(area):
        return sum(long[i]["delta_us"][area] / long[i]["cand"]["P_wall_us"]
                   for i in long) / len(long)

    fracs = {a: frac(a) for a in COUNTED_AREAS}

    def score(areas=(), nodes=False, fixed=0.0, k=1.0, p_parity=False,
              node_parity=False):
        out = []
        for cid, b in base.items():
            p = b["P"]
            if p_parity:
                p = b["P_ref"] if b["band"] != "short" else p
            for a in areas:
                if cid in long:
                    p -= k * long[cid]["delta_us"][a] * 1e-6
                else:
                    p *= 1 - k * fracs[a]
            n = b["n"]
            if nodes and census[cid]["class"] == "longer" and n > b["n_ref"]:
                n -= k * (n - b["n_ref"])
            if node_parity:
                n = b["n_ref"]
            out.append((f_cand - k * fixed + n * p) / b["ref"])
        return geomean(out)

    levers = {
        "session reading (model check)": score(),
        "rules at parity": score(areas=("rules",)),
        "guide at parity": score(areas=("guide",)),
        "longer-class nodes at parity": score(nodes=True),
        "network parse removed": score(fixed=d_parse),
    }
    combined = score(areas=COUNTED_AREAS, nodes=True, fixed=d_parse)
    half = score(areas=COUNTED_AREAS, nodes=True, fixed=d_parse, k=0.5)
    without_fixed = score(areas=COUNTED_AREAS, nodes=True)
    diagnostics = {
        "P at parity on the 13 cells of 0.2 s or more": score(p_parity=True),
        "plus node parity both ways": score(p_parity=True, node_parity=True),
        "F at provari's F": score(fixed=f_cand - f_ref),
        "guide set-up at provari's (arms)": score(fixed=d_guide),
        "guide set-up removed entirely (ceiling)": score(
            fixed=guide_setup["ours"]),
        "combined without the node lever": score(areas=COUNTED_AREAS,
                                                 fixed=d_parse),
        "combined, long cells only": geomean([
            (f_cand - d_parse + (base[c]["n_ref"] if census[c]["class"] ==
             "longer" and base[c]["n"] > base[c]["n_ref"] else base[c]["n"])
             * (base[c]["P"] - sum(long[c]["delta_us"][a] for a in
                                   COUNTED_AREAS) * 1e-6)) / base[c]["ref"]
            for c in long]),
    }
    out = {
        "F_s": {"ref": f_ref, "cand": f_cand},
        "guide_setup_s": guide_setup, "guide_setup_delta_s": d_guide,
        "network_parse_s": d_parse,
        "area_fraction_off_long": fracs,
        "levers": levers,
        "lever_gain": {k: levers["session reading (model check)"] - v
                       for k, v in levers.items()},
        "combined": combined, "combined_half": half,
        "combined_without_fixed": without_fixed,
        "diagnostics": diagnostics,
    }
    (HERE / "sizing.json").write_text(json.dumps(out, indent=2) + "\n")
    print(json.dumps(out, indent=2))


if __name__ == "__main__":
    main()
