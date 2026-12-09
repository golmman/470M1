#!/usr/bin/env bash
# speed plan1 readings on the 8-core host, in plan order, one process at a time.
# solo plan4's aa/ab shape (20 repeats, 5 on the 7 short cells), its
# pvr-unclaimed one-off, and solo plan5's env, identity and rows steps, on
# `close` (the shipped program) against `pgo` (the same tree, profile-guided).
# Usage: readings.sh STEP...
#   steps: env close pgo tool identity aa ab pvr-bytes pvr-unclaimed guard threaded
#          gates release rows gates6
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/speed/measurements/plan1
P2=docs/plans/solo/measurements/plan2
BINS=/tmp/470M1-bins
CLOSE=$BINS/close/470MI
PGO=$BINS/pgo/470MI
PROFILE=pgo/aarch64.profdata
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
WANT=a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e
ROW=(python3 bench/run_bench.py --mode row --guide model --threads 1)
CAND=(--candidate-defaults --candidate-bundled --candidate-threads 1)
# solo plan4 design 2, unchanged: its A/A base medians under 0.2 s get 5.
SHORT=(1eb80b92f92c 4445f150cfad 4610032faa96 9a8566095b1f ae8763570b09 c5809c3fdba1 e026f93c8241)
# Gate 4's one resize: the first A/A (aa-r5/) missed the short bar at 5;
# 20 (the default now) gives the short cells the long cells' 20.
SHORT_REPEATS=${SHORT_REPEATS:-20}
PER=(--repeats 20)
for c in "${SHORT[@]}"; do PER+=(--cell-repeats "$c=$SHORT_REPEATS"); done
# Overrun rule (plan): the threaded diagnostic may drop to 3 repeats.
THREADED_REPEATS=${THREADED_REPEATS:-5}
mkdir -p "$M/builds" "$M/identity" "$M/tool"

# .pvr bytes A/A vs A/B on cells claimed in both. A cell claimed on one
# side only is `missing`, not `differ`: pvr-unclaimed proves it on both.
pvr_bytes() {
  python3 - "$M/aa/proofs/candidate" "$M/ab/proofs/candidate" "$M/pvr-bytes.json" <<'PY'
import hashlib, json, sys
from pathlib import Path
a, b, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
h = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
names = sorted({p.name for p in a.glob("*.pvr")} | {p.name for p in b.glob("*.pvr")})
both = [n for n in names if (a / n).is_file() and (b / n).is_file()]
res = {"cells": len(both), "equal": sum(h(a / n) == h(b / n) for n in both),
       "differ": [n for n in both if h(a / n) != h(b / n)],
       "missing": [n for n in names if n not in both]}
out.write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps(res))
sys.exit(0 if not res["differ"] else 1)
PY
}

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    # solo plan2's env step, unchanged apart from the output path and binary.
    awk '/<<.PY.$/ {f=1; next} f && /^PY$/ {exit} f' "$P2/readings.sh" \
      | python3 - "$M/env.json" "$PROVARI" "$CLOSE"; echo "rc=$?"
    ;;
  close)
    # Preflight: close as booked by solo plan5, else rebuilt from c6bb790.
    if [ ! -x "$CLOSE" ] || [ "$(sha256sum "$CLOSE" | cut -d' ' -f1)" != "$WANT" ]; then
      scripts/build_bin.sh close c6bb790 >/dev/null
    fi
    [ -f "$BINS/close/build.json" ] && cp "$BINS/close/build.json" "$M/builds/close.json"
    got=$(sha256sum "$CLOSE" | cut -d' ' -f1)
    echo "sha256 $got"; [ "$got" = "$WANT" ]; echo "rc=$?"
    ;;
  pgo)
    # Step 2: train (make pgo writes pgo/aarch64.{profdata,json}), then build.
    make pgo; echo "rc=$?"
    cp pgo/aarch64.json "$M/builds/train.json"
    cp "$BINS/pgo-gen-aarch64/build.json" "$M/builds/pgo-gen-aarch64.json"
    PGO_USE=$PROFILE scripts/build_bin.sh pgo worktree >/dev/null \
      && cp "$BINS/pgo/build.json" "$M/builds/pgo.json"; echo "rc=$?"
    ;;
  tool)
    # Gate 3: the tool's refusals, and a deliberately stale profile shows
    # the mismatch counter is not blind (stale.patch: one hot function moved).
    t=$(mktemp -d)
    LLVM_PROFDATA=/usr/bin/llvm-profdata PGO_DIR=$t BINS=$t scripts/pgo_train.sh aarch64 worktree >/dev/null 2>&1
    echo "{\"wrong_tool_rc\": $?}" > "$M/tool/wrong-tool.json"
    LLVM_PROFDATA=/nonexistent/llvm-profdata PGO_DIR=$t BINS=$t scripts/pgo_train.sh aarch64 worktree >/dev/null 2>&1
    echo "{\"missing_tool_rc\": $?}" > "$M/tool/missing-tool.json"
    PGO_GENERATE=$t/g PGO_USE=$PROFILE BINS=$t scripts/build_bin.sh both worktree >/dev/null 2>&1
    echo "{\"both_vars_rc\": $?}" > "$M/tool/both-vars.json"
    rm -rf "$t"
    PGO_USE=$PROFILE scripts/build_bin.sh pgo-stale worktree "$M/tool/stale.patch" >/dev/null \
      && cp "$BINS/pgo-stale/build.json" "$M/tool/pgo-stale.json"; echo "rc=$?"
    ;;
  identity)
    # Gate 2: tree-v1 on pgo; guard cells, hand and default guide, on both.
    python3 bench/identity.py --bin "$PGO" --expect bench/golden/tree-v1.json --cpu 1 --out "$M/identity/expect-pgo.json"; echo "rc=$?"
    for b in close pgo; do
      python3 bench/identity.py --bin "$BINS/$b/470MI" --repeat bench/sets/guard.json --guide hand --cpu 1 --out "$M/identity/repeat-hand-$b.json"; echo "rc=$?"
      python3 bench/identity.py --bin "$BINS/$b/470MI" --repeat bench/sets/guard.json --cpu 1 --out "$M/identity/repeat-default-$b.json"; echo "rc=$?"
    done
    ;;
  aa)
    # Step 3, gate 4: close vs close.
    taskset -c 1 "${ROW[@]}" --side cand --baseline-bin "$CLOSE" --bin "$CLOSE" \
      --set bench/sets/goal-v1.json --tablebases "$TB" "${PER[@]}" "${CAND[@]}" --claim \
      --out "$M/aa"; echo "rc=$?"
    ;;
  ab)
    # Step 4, gate 5: close vs pgo, same shape; then .pvr bytes A/A vs A/B.
    taskset -c 1 "${ROW[@]}" --side cand --baseline-bin "$CLOSE" --bin "$PGO" \
      --set bench/sets/goal-v1.json --tablebases "$TB" "${PER[@]}" "${CAND[@]}" --claim \
      --out "$M/ab"; echo "rc=$?"
    pvr_bytes; echo "rc=$?"
    ;;
  pvr-bytes)
    # Re-read the A/A vs A/B .pvr bytes; no new runs.
    pvr_bytes; echo "rc=$?"
    ;;
  pvr-unclaimed)
    # solo plan4's one-off: a cell without a claim proof in both A/A and A/B
    # gets one proof run on each binary; both checkers read it.
    python3 - "$M" "$CLOSE" "$PGO" "$PROVARI" <<'PY'
import hashlib, json, subprocess, sys
from pathlib import Path
m, base, cand, provari = Path(sys.argv[1]), *sys.argv[2:5]
h = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
def valid(argv):
    done = subprocess.run(argv, capture_output=True, text=True)
    for line in reversed((done.stdout + done.stderr).splitlines()):
        if line.startswith("{"):
            return json.loads(line).get("valid")
aa = json.loads((m / "aa/summary.json").read_text())["cells"]
fens = {c["id"]: c["fen"] for c in aa}
pa, pb = m / "aa/proofs/candidate", m / "ab/proofs/candidate"
todo = sorted(c for c in fens if not ((pa / f"{c}.pvr").is_file() and (pb / f"{c}.pvr").is_file()))
tmp = Path("/tmp/470M1-speed1/pvr-unclaimed"); tmp.mkdir(parents=True, exist_ok=True)
res = {"unclaimed": {}}
for cid in todo:
    rec = {}
    for name, binary in (("close", base), ("pgo", cand)):
        pvr = tmp / f"{cid}-{name}.pvr"; pvr.unlink(missing_ok=True)
        run = subprocess.run(["taskset", "-c", "1", binary, "prove", fens[cid], "--seconds", "10",
                              "--memory", "192", "--json", "--threads", "1", "--proofs", str(pvr)],
                             capture_output=True, text=True)
        out = json.loads(run.stdout.strip().splitlines()[-1])
        rec[name] = {"found": out.get("found"), "mate": out.get("mate"), "nodes": out.get("nodes"),
                     "proof_sha256": h(pvr) if pvr.is_file() else None,
                     "ours": valid([binary, "check", str(pvr)]) if pvr.is_file() else None,
                     "provari": valid([provari, "check", str(pvr)]) if pvr.is_file() else None}
    for side, d in (("aa_claim_sha256", pa), ("ab_claim_sha256", pb)):
        if (d / f"{cid}.pvr").is_file():
            rec[side] = h(d / f"{cid}.pvr")
    shas = {rec["close"]["proof_sha256"], rec["pgo"]["proof_sha256"]} | {
        rec[k] for k in ("aa_claim_sha256", "ab_claim_sha256") if k in rec}
    rec["equal"] = None not in shas and len(shas) == 1
    rec["accepted"] = all(rec[n][k] is True for n in ("close", "pgo") for k in ("ours", "provari"))
    res["unclaimed"][cid] = rec
res["all_equal"] = all(r["equal"] for r in res["unclaimed"].values())
res["all_accepted"] = all(r["accepted"] for r in res["unclaimed"].values())
(m / "pvr-unclaimed.json").write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps(res, indent=2))
sys.exit(0 if res["all_equal"] and res["all_accepted"] else 1)
PY
    echo "rc=$?"
    ;;
  guard)
    # Gate 5's hand guard pair: close vs pgo, --guide hand, one thread.
    taskset -c 1 python3 bench/run_bench.py --mode row --set bench/sets/guard.json --guide hand --threads 1 \
      --side cand --baseline-bin "$CLOSE" --bin "$PGO" --candidate-guide hand --candidate-bundled \
      --candidate-threads 1 --repeats 20 --claim --out "$M/guard-pair"; echo "rc=$?"
    ;;
  threaded)
    # Gate 5's threaded clause: defaults (all cores), best-v1 strong, unpinned.
    "${ROW[@]}" --side cand --baseline-bin "$CLOSE" --bin "$PGO" --set bench/sets/best-v1.json \
      --tablebases "$TB" --repeats "$THREADED_REPEATS" --candidate-defaults --candidate-bundled --claim \
      --out "$M/threaded"; echo "rc=$?"
    ;;
  gates)
    # Gates 2-5 from the files above; no new runs. Gate 1's make test-full
    # result is recorded in the report.
    python3 - "$M" "$WANT" <<'PY'
import json, math, sys
from pathlib import Path
m, want = Path(sys.argv[1]), sys.argv[2]
load = lambda p: json.loads((m / p).read_text())
gm = lambda xs: round(math.exp(sum(map(math.log, xs)) / len(xs)), 4) if xs else None
def pair(name):
    s, c, r = load(f"{name}/summary.json"), load(f"{name}/claims.json")["candidate"], load(f"{name}/results.json")["rows"]
    cells = s["cells"]
    unfound = {side: sum(1 for x in r if x["side"] == side and not x["found"]) for side in ("base", "cand")}
    return {
        "coverage": s["coverage"], "geomean": s["geomean"], "claimed": len(s["claimed"]),
        "unstable": s["unstable"], "censored": s["censored"],
        "bands": {k: {"count": v["count"], "W": v["W"]} for k, v in s.get("bands", {}).items()},
        "all_medians_geomean": gm([x["cand"]["median_wall_s"] / x["base"]["median_wall_s"] for x in cells
                                   if x["base"]["median_wall_s"] and x["cand"]["median_wall_s"]]),
        "counters_identical": {x["id"]: x["counters_identical"] for x in cells},
        "mate_equal": all(x["base"]["mate"] == x["cand"]["mate"] for x in cells),
        "unfound_runs": unfound,
        "threads_seen": {side: sorted({x.get("config_threads") for x in r if x["side"] == side}, key=str)
                         for side in ("base", "cand")},
        "max_wall_s": max(x["wall_s"] for x in r),
        "claims": len(c),
        "claims_accepted": all(x["ours"] is True and x["theirs"] is True for x in c),
    }
P = {n: pair(n) for n in ("aa", "ab", "guard-pair", "threaded")}
# Gate 3: the tool.
train, pb, stale = load("builds/train.json"), load("builds/pgo.json"), load("tool/pgo-stale.json")
gate3 = {"wrong_tool_rc": load("tool/wrong-tool.json")["wrong_tool_rc"],
         "missing_tool_rc": load("tool/missing-tool.json")["missing_tool_rc"],
         "both_vars_rc": load("tool/both-vars.json")["both_vars_rc"],
         "training_runs": len(train["runs"]), "profraw_files": train["profraw_files"],
         "every_run_own_file": all(x.get("profraw_exists") for x in train["runs"]),
         "pgo_mismatch_warnings": pb["pgo_mismatch_warnings"],
         "stale_mismatch_warnings": stale["pgo_mismatch_warnings"],
         "pgo_profile_sha256": (pb.get("pgo") or {}).get("sha256"),
         "trained_profile_sha256": train["profdata_sha256"]}
gate3["pass"] = (gate3["wrong_tool_rc"] == 2 and gate3["missing_tool_rc"] == 2 and gate3["both_vars_rc"] == 2
                 and gate3["training_runs"] == gate3["profraw_files"] and gate3["every_run_own_file"]
                 and gate3["pgo_mismatch_warnings"] == 0 and gate3["stale_mismatch_warnings"] > 0
                 and gate3["pgo_profile_sha256"] == gate3["trained_profile_sha256"])
# Gate 2: same search.
idn = load("identity/expect-pgo.json")["expect"]
rep = {f"{g}-{b}": load(f"identity/repeat-{g}-{b}.json")["repeat"] for g in ("hand", "default") for b in ("close", "pgo")}
guard_bytes = {}
for g in ("hand", "default"):
    for cid, c in rep[f"{g}-close"]["cells"].items():
        o = rep[f"{g}-pgo"]["cells"][cid]
        guard_bytes[f"{g}:{cid}"] = (c["proof_bytes_identical"] and o["proof_bytes_identical"]
            and c["runs"][0]["proof_sha256"] == o["runs"][0]["proof_sha256"]
            and all(c["runs"][0].get(k) == o["runs"][0].get(k) for k in ("mate", "nodes", "child_evals")))
pvr, unc = load("pvr-bytes.json"), load("pvr-unclaimed.json")
ab = P["ab"]
gate2 = {"tree_v1": f'{idn["matched"]}/{idn["total"]}', "pgo_sha256": idn["binary_sha256"],
         "ab_counters_identical": all(v is True for v in ab["counters_identical"].values()),
         "ab_mate_equal": ab["mate_equal"],
         "guard_pair_counters_identical": all(v is True for v in P["guard-pair"]["counters_identical"].values()),
         "pvr_claimed": f'{pvr["equal"]}/{pvr["cells"]}', "pvr_unclaimed_equal": unc["all_equal"],
         "pvr_cells_covered": pvr["equal"] + len(unc["unclaimed"]),
         "guard_bytes": guard_bytes}
gate2["pass"] = (idn["matched"] == idn["total"] == 48 and idn["binary_sha256"] == pb["binary_sha256"]
                 and gate2["ab_counters_identical"] and gate2["ab_mate_equal"]
                 and gate2["guard_pair_counters_identical"] and not pvr["differ"] and unc["all_equal"]
                 and {n[:-4] for n in pvr.get("missing", [])} <= set(unc["unclaimed"])
                 and gate2["pvr_cells_covered"] == 20 and all(guard_bytes.values()))
# Gate 4: host resolution on the A/A.
aa = P["aa"]
gate4 = {"long_W": aa["bands"]["long"]["W"], "short_W": aa["bands"]["short"]["W"], "unstable": len(aa["unstable"])}
gate4["pass"] = abs(gate4["long_W"] - 1) <= 0.004 and abs(gate4["short_W"] - 1) <= 0.02 and gate4["unstable"] <= 5
# Gate 5: keep.
gp, th = P["guard-pair"], P["threaded"]
gate5 = {"strong": ab["geomean"], "claimed": ab["claimed"], "long_W": ab["bands"]["long"]["W"],
         "short_W": ab["bands"]["short"]["W"], "guard_pair": gp["geomean"],
         "threaded": th["geomean"], "threaded_claimed": th["claimed"], "threaded_unfound": th["unfound_runs"],
         "threaded_threads_seen": th["threads_seen"]}
gate5["pass"] = (ab["geomean"] <= 0.95 and gate5["long_W"] <= 0.95 and gate5["short_W"] <= 1.00
                 and gp["geomean"] <= 1.00 and th["geomean"] <= 1.02
                 and th["unfound_runs"]["cand"] <= th["unfound_runs"]["base"])
# Gate 1 (row part): every claim accepted by both checkers.
gate1 = {"claims": sum(p["claims"] for p in P.values()) + 2 * len(unc["unclaimed"]),
         "claims_accepted": all(p["claims_accepted"] for p in P.values()) and unc["all_accepted"],
         "max_wall_s": max(p["max_wall_s"] for p in P.values())}
gate1["pass"] = gate1["claims_accepted"]
res = {"pairs": P, "gate1_claims": gate1, "gate2": gate2, "gate3": gate3, "gate4": gate4, "gate5": gate5,
       "adopt": gate1["pass"] and gate2["pass"] and gate3["pass"] and gate4["pass"] and gate5["pass"]}
(m / "gates.json").write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps({k: v for k, v in res.items() if k != "pairs"}, indent=2))
PY
    echo "rc=$?"
    ;;
  release)
    # Design 4 as a user runs it: make release on the committed profile.
    make release 2> "$M/tool/release.stderr"; echo "rc=$?"
    python3 - "$M" "$PGO" <<'PY'
import hashlib, json, re, sys
from pathlib import Path
m, pgo = Path(sys.argv[1]), Path(sys.argv[2])
h = lambda p: hashlib.sha256(Path(p).read_bytes()).hexdigest()
err = (m / "tool/release.stderr").read_text()
res = {"release_sha256": h("target/release/470MI"), "pgo_sha256": h(pgo),
       "mismatch_warnings": len(re.findall(r"(?im)^warning:.*(profdata|profile|hash mismatch)", err)),
       "plain_notice": "building without a profile" in err}
res["same_binary"] = res["release_sha256"] == res["pgo_sha256"]
(m / "tool/release.json").write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps(res, indent=2))
PY
    ;;
  rows)
    # Step 5 (only if kept): solo plan5's rows and best steps on pgo.
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 3 --bin "$PGO" \
      "${CAND[@]}" --claim --out "$M/goal-strong"; echo "rc=$?"
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --split held-out --tablebases "$TB" --repeats 3 \
      --bin "$PGO" "${CAND[@]}" --claim --out "$M/goal-held-out"; echo "rc=$?"
    taskset -c 1 python3 bench/run_bench.py --mode row --set bench/sets/guard.json --guide hand --threads 1 \
      --candidate-guide hand --candidate-bundled --candidate-threads 1 --bin "$PGO" --claim \
      --out "$M/guard"; echo "rc=$?"
    "${ROW[@]}" --set bench/sets/best-v1.json --tablebases "$TB" --repeats 5 \
      --bin "$PGO" --candidate-defaults --candidate-bundled --claim --out "$M/best-strong"; echo "rc=$?"
    python3 bench/decompose.py "$M/goal-strong" --out "$M/decompose.json" >/dev/null; echo "rc=$?"
    ;;
  gates6)
    # Gate 6 from the rows; 18985 read apart in the goal score.
    python3 - "$M" <<'PY'
import json, math, sys
from pathlib import Path
m = Path(sys.argv[1])
load = lambda p: json.loads((m / p).read_text())
gm = lambda xs: round(math.exp(sum(map(math.log, xs)) / len(xs)), 4) if xs else None
def row(name):
    s, c, r = load(f"{name}/summary.json"), load(f"{name}/claims.json"), load(f"{name}/results.json")["rows"]
    cells = s["cells"]
    full = lambda side: sum(1 for x in cells if x[side]["found"] == len(x[side]["walls_s"]) and x[side]["found"] > 0)
    out = {"geomean": s["geomean"], "claimed": len(s["claimed"]), "coverage": s["coverage"],
           "unstable": s["unstable"], "censored": s["censored"],
           "cand_found_cells": full("cand"), "ref_found_cells": full("ref"), "cells": len(cells),
           "cand_threads_seen": sorted({x.get("config_threads") for x in r if x["side"] == "cand"}, key=str),
           "cand_unfound_runs": sum(1 for x in r if x["side"] == "cand" and not x["found"]),
           "max_wall_s": max(x["wall_s"] for x in r),
           "claims": len(c["candidate"]) + len(c["reference"]),
           "claims_accepted": all(x["ours"] is True and x["theirs"] is True for x in c["candidate"])
                              and all(x["verdict"] is True for x in c["reference"])}
    if "bands" in s:
        out["bands"] = {k: {kk: v.get(kk) for kk in ("count", "W", "N", "P")} for k, v in s["bands"].items()}
    out["factors"] = {x["id"]: x["factor"] for x in cells if x["status"] == "claimed"}
    return out
R = {n: row(n) for n in ("goal-strong", "goal-held-out", "guard", "best-strong")}
gs, gh, gd, bs = R["goal-strong"], R["goal-held-out"], R["guard"], R["best-strong"]
best_wo = gm([f for cid, f in bs["factors"].items() if not cid.startswith("18985")])
gate6 = {"headline": gs["geomean"], "headline_found": f'{gs["cand_found_cells"]} vs {gs["ref_found_cells"]}',
         "long": gs["bands"]["long"], "short": gs["bands"]["short"],
         "held_out": gh["geomean"], "held_out_delta": round(gh["geomean"] - gs["geomean"], 4),
         "guard": gd["geomean"], "goal_score": bs["geomean"], "goal_score_without_18985": best_wo,
         "goal_18985_factor": next((f for cid, f in bs["factors"].items() if cid.startswith("18985")), None),
         "goal_found": f'{bs["cand_found_cells"]} vs {bs["ref_found_cells"]}',
         "threads_seen": {n: R[n]["cand_threads_seen"] for n in R},
         "claims": sum(r["claims"] for r in R.values()),
         "claims_accepted": all(r["claims_accepted"] for r in R.values()),
         "max_wall_s": max(r["max_wall_s"] for r in R.values())}
gate6["pass"] = (gate6["claims_accepted"]
                 and gs["cand_found_cells"] >= gs["ref_found_cells"] and gh["cand_found_cells"] >= gh["ref_found_cells"]
                 and gh["geomean"] <= gs["geomean"] + 0.15 and gd["geomean"] <= 1.05
                 and bs["geomean"] <= 0.5 and bs["cand_found_cells"] >= bs["ref_found_cells"]
                 and all(R[n]["cand_threads_seen"] == [1] for n in ("goal-strong", "goal-held-out", "guard"))
                 and bs["cand_threads_seen"] == [8])
res = {"rows": R, "gate6": gate6}
(m / "gates6.json").write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps(gate6, indent=2))
PY
    echo "rc=$?"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
