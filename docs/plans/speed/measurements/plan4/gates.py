#!/usr/bin/env python3
"""Plan 4 gates 3-6 from the recorded files; no new runs. One-off."""
import json
import math
import sys
from pathlib import Path

m = Path(sys.argv[1])
load = lambda p: json.loads((m / p).read_text())


def band(d):
    return {k: v["ratio_to_first"] for k, v in d["cells"].items() for _ in [0]}


def ratios(d, side):
    return {cid: c["sides"][side]["ratio_to_first"] for cid, c in d["cells"].items()}


def geo(xs):
    return math.exp(sum(math.log(x) for x in xs) / len(xs))


g = {}
prof = load("builds/trained-profile.json")
g["gate3"] = {
    "source_commit": prof["source"]["commit"],
    "dirty_field_absent": "dirty" not in prof["source"],
    "train_sha256": prof["train"]["sha256"],
    "runs": len(prof["runs"]),
    "profraw_files": prof["profraw_files"],
    "llvm_profdata": prof["llvm_profdata"]["version"],
    "rustc_llvm": next(l.split(": ")[1] for l in prof["rustc"] if l.startswith("LLVM version")),
    "profdata_sha256": prof["profdata_sha256"],
    "differs_from_committed": prof["profdata_sha256"] != "146acf88ce31c07c6c004066978c0e1ee858639e3e0fc8f34870e067bb41da38",
}
base, cand = load("builds/base.json"), load("builds/cand.json")
g["gate3"]["base_binary"] = base["binary_sha256"]
g["gate3"]["cand_binary"] = cand["binary_sha256"]
g["gate3"]["base_reproduces_f803b6aa"] = base["binary_sha256"] == "f803b6aa76ef9e44aa88739973d52d76147450ae9365acf1e1ae98bf98c2d8a2"
g["gate3"]["mismatch_warnings"] = [base["pgo_mismatch_warnings"], cand["pgo_mismatch_warnings"]]
g["gate3"]["pass"] = (
    g["gate3"]["dirty_field_absent"] and g["gate3"]["train_sha256"] == "c110f8445d3e366005d7ec4483afc29ffe830642705baf73b8ff1160407de952"
    and g["gate3"]["runs"] == 10 and g["gate3"]["profraw_files"] == 10
    and g["gate3"]["llvm_profdata"] == g["gate3"]["rustc_llvm"]
    and g["gate3"]["differs_from_committed"]
    and g["gate3"]["mismatch_warnings"] == [0, 0]
    and base["pgo"]["sha256"] == "146acf88ce31c07c6c004066978c0e1ee858639e3e0fc8f34870e067bb41da38"
    and cand["pgo"]["sha256"] == prof["profdata_sha256"]
)

aa_long = load("aa/long.json")
r = ratios(aa_long, "aa")
g["gate4"] = {
    "aa_long_geomean": aa_long["ratio_geomean"]["aa"],
    "aa_long_max_abs_dev": max(abs(x - 1) for x in r.values()),
    "aa_long_cells": len(r),
    "aa_short_geomean": load("aa/short.json")["ratio_geomean"]["aa"],
    "aa_short_resized_geomean": load("aa/short-resized.json")["ratio_geomean"]["aa"],
    "cpu": aa_long["cpu"],
}
g["gate4"]["pass"] = abs(g["gate4"]["aa_long_geomean"] - 1) <= 0.004 and g["gate4"]["cpu"] == "4"

ab_long = load("ab/long.json")
rl = ratios(ab_long, "cand")
ab_short = load("ab/short.json")
rs = ratios(ab_short, "cand")
guard = load("guard/cand-vs-base.json")
rg = ratios(guard, "cand")
threaded = load("threaded/summary.json")
stalls = []
for c in threaded["cells"]:
    for side in ("base", "cand"):
        if c[side]["found"] < len(c[side]["walls_s"]):
            stalls.append([c["id"], side])
g["gate5"] = {
    "long_geomean": ab_long["ratio_geomean"]["cand"],
    "long_worst": max(rl.values()),
    "long_cells": len(rl),
    "long_counters_identical": all(c["counters_identical"] for c in ab_long["cells"].values()),
    "short_geomean": ab_short["ratio_geomean"]["cand"],
    "guard_cand_vs_base": guard["ratio_geomean"]["cand"],
    "guard_worst": max(rg.values()),
    "defaults_cand_vs_base": threaded["geomean"],
    "defaults_claimed": threaded["coverage"],
    "defaults_unstable": len(threaded["unstable"]),
    "defaults_stalls": stalls,
}
g["gate5"]["pass"] = (
    g["gate5"]["long_geomean"] <= 0.95 and g["gate5"]["long_worst"] <= 1.01
    and g["gate5"]["long_counters_identical"] and g["gate5"]["short_geomean"] <= 1.05
    and g["gate5"]["guard_cand_vs_base"] <= 1.02
    and g["gate5"]["defaults_cand_vs_base"] <= 1.02 and not stalls
)

release = load("builds/release-adopted.json")
g["gate6"] = {
    "release_binary": release["binary_sha256"],
    "measured_candidate": cand["binary_sha256"],
    "mismatch_warnings": release["mismatch_warnings"],
    "pass": release["binary_sha256"] == cand["binary_sha256"] and release["mismatch_warnings"] == 0,
}

proofs = load("proofs.json")
g["gate1_2"] = {
    "proof_cells": len(proofs["cells"]),
    "all_bytes_equal": all(c["bytes_equal"] for c in proofs["cells"].values()),
    "all_counters_equal": all(c["counters_equal"] for c in proofs["cells"].values()),
    "all_accepted": all(c["accepted"] for c in proofs["cells"].values()),
    "identity_base": load("identity/tree-v2-cpu4.json").get("pass") if "pass" in load("identity/tree-v2-cpu4.json") else None,
}
g["gate1_2"]["pass"] = (g["gate1_2"]["all_bytes_equal"] and g["gate1_2"]["all_counters_equal"]
                        and g["gate1_2"]["all_accepted"])
(m / "gates.json").write_text(json.dumps(g, indent=2) + "\n")
print(json.dumps(g, indent=2))
sys.exit(0 if all(g[k]["pass"] for k in ("gate3", "gate4", "gate5", "gate6", "gate1_2")) else 1)
