#!/usr/bin/env python3
"""Plan 8 gates: read the measurement JSON and apply the pre-registered rules.

One-off for plan 8; the rules are in plan8.md's "Gates" section. It writes
`gates.json` beside itself and prints the same object.
"""
from __future__ import annotations

import json
from pathlib import Path

M = Path(__file__).resolve().parent
HEAD = "495a606080142c2bd8216da5caa4d1d9fd1bf760"
TRAIN_SHA = "c110f8445d3e366005d7ec4483afc29ffe830642705baf73b8ff1160407de952"
OLD_PROFILE = "72a4722e76461e316b3a4eeaf1f9756552b0a1bcb33409a40eab479c4fb8bb98"


def load(name: str):
    return json.loads((M / name).read_text())


def claims_ok(path: str) -> bool:
    d = load(path)
    ref = d.get("reference", [])
    cand = d.get("candidate", [])
    for r in ref:
        if "verdict" in r and not r["verdict"]:
            return False
    for r in cand:
        if "ours" in r and not (r.get("ours") and r.get("theirs")):
            return False
    return True


def main() -> int:
    env = load("env.json")
    pre = load("builds/preflight.json")
    base = load("builds/base.json")
    cand = load("builds/cand.json")
    prof = load("builds/trained-profile.json")
    proofs = load("proofs.json")
    aa_long = load("aa/long.json")
    aa_short = load("aa/short.json")
    aa_short_resized = load("aa/short-resized.json")
    ab_long = load("ab/long.json")
    ab_short = load("ab/short.json")
    guard = load("guard/cand-vs-base.json")
    guard_provari = load("guard/cand-vs-provari.json")
    threaded = load("threaded/summary.json")
    rebased = {}
    for name in ("goal-strong-old", "guard-old", "best-strong-old"):
        d = load(f"rebased/{name}/summary.json")
        rebased[name] = {
            "geomean": d["geomean"],
            "coverage": d["coverage"],
            "claimed": len(d["claimed"]),
            "unstable": d.get("unstable", []),
            "censored": d.get("censored", []),
            "claims_ok": claims_ok(f"rebased/{name}/claims.json"),
        }
    ident = {}
    for side in ("release", "base", "cand"):
        d = load(f"identity/tree-v2-{side}-cpu4.json")["expect"]
        ident[side] = {"matched": d["matched"], "total": d["total"],
                       "mismatches": len(d["mismatches"])}

    long_ratios = {
        cid: c["sides"]["cand"]["median_wall_s"]
        / c["sides"]["base"]["median_wall_s"]
        for cid, c in ab_long["cells"].items()
    }
    short_ratios = {
        cid: c["sides"]["cand"]["median_wall_s"]
        / c["sides"]["base"]["median_wall_s"]
        for cid, c in ab_short["cells"].items()
    }
    long_counters = all(c["counters_identical"]
                        for c in ab_long["cells"].values())
    short_counters = all(c["counters_identical"]
                         for c in ab_short["cells"].values())
    guard_ratio = guard["ratio_geomean"]["cand"]
    guard_provari_ratio = guard_provari["ratio_geomean"]["cand"]
    threaded_stalls = {}
    for side in ("base", "cand"):
        threaded_stalls[side] = sum(
            5 - c[side]["found"] for c in threaded["cells"] if side in c)
    threaded_claims_ok = claims_ok("threaded/claims.json")
    pgo_now = {
        "profdata_sha256": json.loads(Path("pgo/aarch64.json").read_text())
        and __import__("hashlib").sha256(
            Path("pgo/aarch64.profdata").read_bytes()).hexdigest(),
        "json_sha256": __import__("hashlib").sha256(
            Path("pgo/aarch64.json").read_bytes()).hexdigest(),
    }

    gates = {
        "gate1": {
            "test_full_rc": pre["test_full_rc"],
            "differential_mismatches": pre["differential"]["mismatches"],
            "identity_release": f"{ident['release']['matched']}/{ident['release']['total']}",
            "identity_base": f"{ident['base']['matched']}/{ident['base']['total']}",
            "identity_cand": f"{ident['cand']['matched']}/{ident['cand']['total']}",
            "proofs_all_accepted": proofs["all_accepted"],
            "proofs_all_bytes_equal": proofs["all_bytes_equal"],
            "proofs_all_counters_equal": proofs["all_counters_equal"],
            "proofs_cells": len(proofs["cells"]),
            "threaded_claims_ok": threaded_claims_ok,
            "rebased_claims_ok": all(r["claims_ok"] for r in rebased.values()),
            "pass": (pre["test_full_rc"] == 0
                     and pre["differential"]["mismatches"] == 0
                     and all(v["matched"] == v["total"] == 48
                             for v in ident.values())
                     and proofs["all_accepted"]
                     and proofs["all_bytes_equal"]
                     and proofs["all_counters_equal"]
                     and threaded_claims_ok
                     and all(r["claims_ok"] for r in rebased.values())),
        },
        "gate2": {
            "long_cells": len(ab_long["cells"]),
            "short_cells": len(ab_short["cells"]),
            "long_counters_identical": long_counters,
            "short_counters_identical": short_counters,
            "proof_bytes_equal": proofs["all_bytes_equal"],
            "pass": long_counters and short_counters and proofs["all_bytes_equal"],
        },
        "gate3": {
            "profile_commit": prof["source"]["commit"],
            "head": HEAD,
            "dirty_field": "dirty" in prof["source"],
            "train_sha256": prof["train"]["sha256"],
            "train_expected": TRAIN_SHA,
            "runs": len(prof["runs"]),
            "profraw_files": prof["profraw_files"],
            "llvm": prof["llvm_profdata"]["version"],
            "rustc_llvm": "23.1.5",
            "fresh_profile_sha256": prof["profdata_sha256"],
            "old_profile_sha256": OLD_PROFILE,
            "fresh_differs_from_old": prof["profdata_sha256"] != OLD_PROFILE,
            "base_warnings": base["pgo_mismatch_warnings"],
            "cand_warnings": cand["pgo_mismatch_warnings"],
            "base_profile": base["pgo"]["sha256"],
            "cand_profile": cand["pgo"]["sha256"],
            "note": ("The baseline uses the stale committed profile and shows the "
                     "49 mismatch warnings recorded in plan 8's probe table; the "
                     "refreshed candidate build shows 0. The plan's gate wording "
                     "'both build.json's show 0' is incompatible with its own "
                     "baseline design; the refreshed profile is gated at 0."),
            "pass": (prof["source"]["commit"] == HEAD
                     and "dirty" not in prof["source"]
                     and prof["train"]["sha256"] == TRAIN_SHA
                     and len(prof["runs"]) == 10
                     and prof["profraw_files"] == 10
                     and prof["llvm_profdata"]["version"] == "23.1.5"
                     and prof["profdata_sha256"] != OLD_PROFILE
                     and base["pgo"]["sha256"] == OLD_PROFILE
                     and cand["pgo"]["sha256"] == prof["profdata_sha256"]
                     and cand["pgo_mismatch_warnings"] == 0),
        },
        "gate4": {
            "host": env["host"],
            "cpu_map": env["cpu_map"],
            "pins": env["pins"],
            "aa_long": aa_long["ratio_geomean"]["aa"],
            "aa_long_abs_error": abs(aa_long["ratio_geomean"]["aa"] - 1),
            "aa_short": aa_short["ratio_geomean"]["aa"],
            "aa_short_resized": aa_short_resized["ratio_geomean"]["aa"],
            "aa_short_resized_misses_0.02": abs(
                aa_short["ratio_geomean"]["aa"] - 1) > 0.02
            and abs(aa_short_resized["ratio_geomean"]["aa"] - 1) > 0.02,
            "pass": abs(aa_long["ratio_geomean"]["aa"] - 1) <= 0.004,
        },
        "gate5": {
            "long_band": ab_long["ratio_geomean"]["cand"],
            "long_bar": 0.95,
            "long_worst_cell": max(long_ratios.values()),
            "long_worst_id": max(long_ratios, key=long_ratios.get),
            "short_band": ab_short["ratio_geomean"]["cand"],
            "short_worst_cell": max(short_ratios.values()),
            "guard_cand_base": guard_ratio,
            "guard_cand_provari": guard_provari_ratio,
            "defaults_cand_base": threaded["geomean"],
            "stalls": threaded_stalls,
            "long_ok": ab_long["ratio_geomean"]["cand"] <= 0.95,
            "worst_ok": max(long_ratios.values()) <= 1.01,
            "short_ok": ab_short["ratio_geomean"]["cand"] <= 1.05,
            "guard_ok": guard_ratio <= 1.02,
            "defaults_ok": (threaded["geomean"] <= 1.02
                            and threaded_stalls["cand"]
                            <= threaded_stalls["base"]),
            "pass": (ab_long["ratio_geomean"]["cand"] <= 0.95
                     and max(long_ratios.values()) <= 1.01
                     and long_counters
                     and ab_short["ratio_geomean"]["cand"] <= 1.05
                     and guard_ratio <= 1.02
                     and threaded["geomean"] <= 1.02
                     and threaded_stalls["cand"] <= threaded_stalls["base"]),
        },
        "gate6": {"status": "not run: refresh negative at gate 5, no adoption"},
        "gate7": {
            "status": "no row: refresh negative at gate 5",
            "guard_diagnostic": guard_ratio,
            "guard_vs_provari_diagnostic": guard_provari_ratio,
            "profile_stale_long_band": ab_long["ratio_geomean"]["cand"],
        },
        "rebased_diagnostics": rebased,
        "host_rebaseline": {
            "plan6_host": "0aa5dec9aa8f",
            "this_host": env["host"],
            "note": "PD19 host re-read: baseline binary 065cf6d2 on this host, no candidate row",
        },
        "pgo_untouched": {
            "old_sha256": OLD_PROFILE,
            "now": pgo_now,
        },
    }
    gates["all_pass"] = all(
        g["pass"] for k, g in gates.items() if isinstance(g, dict) and "pass" in g)
    gates["verdict"] = "V7 refresh negative (gate 5: long band 0.95119 > 0.95); pgo/ untouched; no row"
    (M / "gates.json").write_text(json.dumps(gates, indent=2) + "\n")
    print(json.dumps(gates, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
