"""tune plan 2's pre-registered gates 2-7 (and gate 1's claim part) from the
files under this directory; no runs. Usage: gates.py [GATE...] (default all
whose inputs exist); writes gates.json with every gate read so far.

Recorded interpretations (Detail, fixed before the A/A ran):
- Gate 2 scores come from bench/sweep_score.py with --long-from plan 1's
  selection and groups S, U.
- Gate 6 "coverage 20/20": the candidate found on every repeat of all 20
  strong cells (a base-unstable cell books no factor but still counts as
  covered); the summary's claimed coverage is reported beside it.
- Gate 6 threaded "<= 1.02 with 18985 read apart": the geomean of the
  claimed factors without 18985 gates; the full geomean and 18985's factor
  are reported. Stalls = candidate runs that found no win, against base's.
- Gate 7 "coverage >= the reference's": cells found on every repeat.
"""
from __future__ import annotations

import json
import math
import sys
from pathlib import Path

M = Path(__file__).resolve().parent
EF_RISERS = ("3004", "d5fc", "ca6a")


def load(p):
    return json.loads((M / p).read_text())


def gm(xs):
    xs = list(xs)
    return round(math.exp(sum(map(math.log, xs)) / len(xs)), 4) if xs else None


def row(name):
    s, r = load(f"{name}/summary.json"), load(f"{name}/results.json")["rows"]
    c = load(f"{name}/claims.json") if (M / f"{name}/claims.json").is_file() else {}
    cells = s["cells"]
    sides = [k for k in ("ref", "base", "cand") if k in cells[0]]
    full = {side: sum(1 for x in cells if x[side]["found"] == len(x[side]["walls_s"]) and x[side]["found"] > 0)
            for side in sides}
    cand_claims = c.get("candidate", [])
    ref_claims = c.get("reference", [])
    return {
        "geomean": s["geomean"], "coverage": s["coverage"], "claimed": len(s["claimed"]),
        "unstable": s["unstable"], "censored": s["censored"], "cells": len(cells),
        "found_cells": full,
        "bands": {k: {kk: v.get(kk) for kk in ("count", "W", "N", "P")} for k, v in s.get("bands", {}).items()},
        "factors": {x["id"]: x["factor"] for x in cells if x["status"] == "claimed"},
        "mates": {x["id"]: {side: x[side].get("mate") for side in sides} for x in cells},
        "unfound_runs": {side: sum(1 for x in r if x["side"] == side and not x["found"]) for side in sides},
        "cand_threads_seen": sorted({x.get("config_threads") for x in r if x["side"] == "cand"}, key=str),
        "max_wall_s": max(x["wall_s"] for x in r),
        "claims": len(cand_claims) + len(ref_claims),
        "claims_accepted": all(x["ours"] is True and x["theirs"] is True for x in cand_claims)
                           and all(x["verdict"] is True for x in ref_claims),
    }


def apart(factors, prefix):
    return gm(f for cid, f in factors.items() if not cid.startswith(prefix)), next(
        (f for cid, f in factors.items() if cid.startswith(prefix)), None)


def gate2():
    def arms(name):
        s = load(name)["arms"]
        return {a: {"score": v["score"], "U": v["groups"]["U"]["score"], "S": v["groups"]["S"]["score"],
                    "short": v["short"], "lost_cells": v["lost_cells"], "n": v["n"]} for a, v in s.items()}
    p = arms("pick-score.json")
    s8 = p["EF_B_8"]["score"]
    v = min(p, key=lambda a: p[a]["score"])
    out = {"seeds_7_9": p, "lowest": v, "stop_8_above_1": s8 > 1.00,
           "needs_10_12": v != "EF_B_8" and p[v]["score"] <= s8 - 0.03}
    if out["stop_8_above_1"]:
        out["adopt"] = None
    elif not out["needs_10_12"]:
        out["adopt"] = "EF_B_8"
    elif (M / "pick2-score.json").is_file():
        q = arms("pick2-score.json")
        out["seeds_10_12"] = q
        ok = (q[v]["score"] <= q["EF_B_8"]["score"] - 0.02 and q[v]["U"] is not None
              and q[v]["U"] <= 1.00 and len(q[v]["lost_cells"]) <= 1)
        out["adopt"] = v if ok else "EF_B_8"
    else:
        out["adopt"] = "pending seeds 10-12"
    out["pass"] = out["adopt"] not in (None, "pending seeds 10-12")
    return out


def gate3():
    b = load("builds/ef.json")
    t = load("identity/expect-v2-tune.json")["expect"]
    rel = load("builds/release.json")
    out = {"pgo_mismatch_warnings": b.get("pgo_mismatch_warnings"), "ef_sha256": b.get("binary_sha256"),
           "release_same_binary": rel["release_sha256"] == b.get("binary_sha256"),
           "tune_vs_tree_v2": f'{t["matched"]}/{t["total"]}', "tune_censored": len(t["censored"])}
    out["pass"] = (out["pgo_mismatch_warnings"] == 0 and t["matched"] == t["total"] == 48
                   and out["release_same_binary"])
    return out


def gate4():
    w, e = (load("identity/write-v2-ef.json")["expect"],
            load("identity/expect-v2-ef.json")["expect"])
    reps = {g: load(f"identity/repeat-{g}-ef.json")["repeat"]["cells"] for g in ("hand", "default")}
    ok = {f"{g}:{cid}": c["identical"] and c["proof_bytes_identical"] and c["logging_and_proofs_do_not_move"]
          for g, cells in reps.items() for cid, c in cells.items()}
    out = {"tree_v1_mismatches": len(w["mismatches"]), "tree_v1_matched": f'{w["matched"]}/{w["total"]}',
           "tree_v2": f'{e["matched"]}/{e["total"]}', "same_binary": w["binary_sha256"] == e["binary_sha256"],
           "guard_repeat": ok}
    out["pass"] = (out["tree_v1_mismatches"] > 0 and e["matched"] == e["total"] == 48
                   and out["same_binary"] and all(ok.values()))
    return out


def gate5():
    aa = row("aa")
    out = {"strong": aa["geomean"], "long_W": aa["bands"]["long"]["W"], "short_W": aa["bands"]["short"]["W"],
           "unstable": len(aa["unstable"]), "coverage": aa["coverage"]}
    out["pass"] = (abs(out["strong"] - 1) <= 0.01 and abs(out["long_W"] - 1) <= 0.01
                   and abs(out["short_W"] - 1) <= 0.02 and out["unstable"] <= 5)
    return out


def gate6():
    ab, gp, th = row("ab"), row("guard-pair"), row("threaded")
    th_wo, th_18985 = apart(th["factors"], "18985")
    out = {"strong": ab["geomean"], "long_W": ab["bands"]["long"]["W"], "short_W": ab["bands"]["short"]["W"],
           "claimed": ab["coverage"], "cand_found_cells": ab["found_cells"]["cand"], "cells": ab["cells"],
           "threaded": th["geomean"], "threaded_without_18985": th_wo, "threaded_18985": th_18985,
           "threaded_unfound": th["unfound_runs"], "threaded_threads_seen": th["cand_threads_seen"],
           "guard_pair": gp["geomean"], "guard_pair_factors": gp["factors"]}
    out["pass"] = (ab["geomean"] <= 0.97 and out["long_W"] <= 0.95 and out["short_W"] <= 1.05
                   and ab["found_cells"]["cand"] == ab["cells"] == 20
                   and th_wo is not None and th_wo <= 1.02
                   and th["unfound_runs"]["cand"] <= th["unfound_runs"]["base"])
    return out


def gate7():
    R = {n: row(n) for n in ("goal-strong", "goal-held-out", "guard", "best-strong", "best-held-out")}
    gs, gh, gd, bs, bh = (R[n] for n in R)
    best_wo, best_18985 = apart(bs["factors"], "18985")
    out = {"headline": gs["geomean"], "headline_found": gs["found_cells"],
           "long": gs["bands"]["long"], "short": gs["bands"]["short"], "mid": gs["bands"].get("mid"),
           "held_out": gh["geomean"], "held_out_delta": round(gh["geomean"] - gs["geomean"], 4),
           "held_out_found": gh["found_cells"], "guard": gd["geomean"], "guard_factors": gd["factors"],
           "goal_score": bs["geomean"], "goal_score_without_18985": best_wo, "goal_18985": best_18985,
           "goal_found": bs["found_cells"], "goal_held_out": bh["geomean"], "goal_held_out_found": bh["found_cells"],
           "risers": {cid: f for cid, f in bs["factors"].items() if cid.startswith(EF_RISERS)},
           "mates_goal_strong": gs["mates"],
           "threads_seen": {n: R[n]["cand_threads_seen"] for n in R}}
    if (M / "decompose.json").is_file():
        out["decompose"] = load("decompose.json")
    out["pass"] = (gs["found_cells"]["cand"] >= gs["found_cells"]["ref"]
                   and gh["found_cells"]["cand"] >= gh["found_cells"]["ref"]
                   and gh["geomean"] <= gs["geomean"] + 0.15 and gd["geomean"] <= 1.05
                   and bs["geomean"] <= 0.5 and bs["found_cells"]["cand"] >= bs["found_cells"]["ref"]
                   and all(R[n]["cand_threads_seen"] == [1] for n in ("goal-strong", "goal-held-out", "guard")))
    return out


def gate1():
    names = [n for n in ("aa", "ab", "guard-pair", "threaded", "goal-strong", "goal-held-out", "guard",
                         "best-strong", "best-held-out") if (M / f"{n}/summary.json").is_file()]
    rows = {n: row(n) for n in names}
    out = {"rows_read": names, "claims": sum(r["claims"] for r in rows.values()),
           "claims_accepted": all(r["claims_accepted"] for r in rows.values())}
    if (M / "stress-best.json").is_file():
        s = load("stress-best.json")["summary"]
        out["stress"] = {k: s[k] for k in ("runs", "found", "accepted_both", "vetoes", "stalls", "tails",
                                           "overruns", "panics", "nonzero_exit", "max_wall_s", "threads_seen")}
        out["stress_ok"] = not (s["vetoes"] or s["overruns"] or s["panics"] or s["nonzero_exit"])
    out["pass"] = out["claims_accepted"] and out.get("stress_ok", True)
    return out


GATES = {"2": gate2, "3": gate3, "4": gate4, "5": gate5, "6": gate6, "7": gate7, "1": gate1}


def main(argv):
    path = M / "gates.json"
    res = json.loads(path.read_text()) if path.is_file() else {}
    for g in argv or list(GATES):
        try:
            res[f"gate{g}"] = GATES[g]()
        except FileNotFoundError as e:
            if argv:
                raise
            print(f"gate{g}: skipped, missing {Path(e.filename).relative_to(M)}", file=sys.stderr)
    path.write_text(json.dumps(res, indent=2) + "\n")
    print(json.dumps({k: {kk: vv for kk, vv in v.items() if kk in ("pass", "adopt", "strong", "headline",
                                                                     "goal_score", "tree_v2", "threaded_without_18985")}
                      for k, v in res.items()}, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
