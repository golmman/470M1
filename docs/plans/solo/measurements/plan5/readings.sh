#!/usr/bin/env bash
# solo plan5 readings on the 8-core host, in plan order, one process at a time.
# Design 2: plan 4's env and rows steps, parallel plan 3's r1, r3, r5 (the
# m8t arm only) and r6 (no 18985 arm), same tools and pins, on `close`.
# Usage: readings.sh STEP...
#   steps: env build-close identity rows best equal8 stress gates tail18985
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/solo/measurements/plan5
P2=docs/plans/solo/measurements/plan2
BINS=/tmp/470M1-bins
CLOSE=$BINS/close/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
ROW=(python3 bench/run_bench.py --mode row --guide model --threads 1)
CAND=(--candidate-defaults --candidate-bundled --candidate-threads 1)
WANT=a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e
mkdir -p "$M/builds" "$M/identity" "$M/tail18985"

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    # plan 2's env step, unchanged apart from the output path and binary.
    awk '/<<.PY.$/ {f=1; next} f && /^PY$/ {exit} f' "$P2/readings.sh" \
      | python3 - "$M/env.json" "$PROVARI" "$CLOSE"; echo "rc=$?"
    ;;
  build-close)
    scripts/build_bin.sh close HEAD >/dev/null && cp "$BINS/close/build.json" "$M/builds/close.json"
    got=$(sha256sum "$CLOSE" | cut -d' ' -f1)
    echo "sha256 $got"; [ "$got" = "$WANT" ]; echo "rc=$?"
    ;;
  identity)
    # parallel plan 3's r1 (done item 4).
    python3 bench/identity.py --bin "$CLOSE" --expect bench/golden/tree-v1.json --cpu 1 --out "$M/identity/identity-close.json"; echo "rc=$?"
    python3 bench/identity.py --bin "$CLOSE" --repeat bench/sets/guard.json --cpu 1 --out "$M/identity/repeat-close.json"; echo "rc=$?"
    ;;
  rows)
    # plan 4's rows step (done items 1-3).
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 3 --bin "$CLOSE" \
      "${CAND[@]}" --claim --out "$M/goal-strong"; echo "rc=$?"
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --split held-out --tablebases "$TB" --repeats 3 \
      --bin "$CLOSE" "${CAND[@]}" --claim --out "$M/goal-held-out"; echo "rc=$?"
    taskset -c 1 python3 bench/run_bench.py --mode row --set bench/sets/guard.json --guide hand --threads 1 \
      --candidate-guide hand --candidate-bundled --candidate-threads 1 --bin "$CLOSE" --claim \
      --out "$M/guard"; echo "rc=$?"
    python3 bench/decompose.py "$M/goal-strong" --out "$M/decompose.json" >/dev/null; echo "rc=$?"
    ;;
  best)
    # parallel plan 3's r3: defaults, unpinned (done item 5).
    "${ROW[@]}" --set bench/sets/best-v1.json --tablebases "$TB" --repeats 5 \
      --bin "$CLOSE" --candidate-defaults --candidate-bundled --claim --out "$M/best-strong"; echo "rc=$?"
    "${ROW[@]}" --set bench/sets/best-v1.json --split held-out --tablebases "$TB" --repeats 5 \
      --bin "$CLOSE" --candidate-defaults --candidate-bundled --claim --out "$M/best-held-out"; echo "rc=$?"
    ;;
  equal8)
    # parallel plan 3's r5, m8t arm only (design 4); ab.py appends --threads 1
    # to a side naming none, so the default side names its effective count.
    python3 bench/ab.py --side m8t "$PROVARI" --side d8 "$CLOSE" \
      --side-args m8t "--guide model --seed 0 --threads 8 --tablebases $TB" --side-args d8 "--threads 8" \
      --cells bench/sets/best-v1.json:strong --repeats 5 --cpu 0-7 --out "$M/equal-threads-8.json" \
      -- --seconds 10 --memory 192 --json; echo "rc=$?"
    ;;
  stress)
    # parallel plan 3's r6 without the 18985 arm, 3 repeats.
    python3 bench/stress.py --bin "$CLOSE" --cells bench/sets/best-v1.json:all --repeats 3 \
      --proofs /tmp/470M1-stress/solo5/best --out "$M/stress-best.json"; echo "rc=$?"
    ;;
  tail18985)
    # Diagnostic, not a gate (scope change, Detail): best-strong's 18985 ran
    # 3 of 5 default runs past 2 s. Same cell, defaults, close then base
    # (parallel plan 3's program, 64012768...), in two alternating halves.
    for half in 1 2; do
      for b in close base; do
        python3 bench/stress.py --bin "$BINS/$b/470MI" --cells 18985b7b1ff9 --repeats 15 \
          --proofs "/tmp/470M1-stress/solo5/18985-$b-$half" --out "$M/tail18985/$b-$half.json"; echo "rc=$?"
      done
    done
    ;;
  gates)
    # Gates 1-5 from the files above; no new runs.
    python3 - "$M" "$WANT" <<'PY'
import json, math, sys
from pathlib import Path
m, want = Path(sys.argv[1]), sys.argv[2]
load = lambda p: json.loads((m / p).read_text())
CAP = 10.0
def row(name):
    s, c, r = load(f"{name}/summary.json"), load(f"{name}/claims.json"), load(f"{name}/results.json")
    cells = s["cells"]
    rows = r["rows"]
    out = {
        "geomean": s["geomean"], "claimed": len(s["claimed"]) if isinstance(s["claimed"], list) else s["claimed"],
        "coverage_summary": s["coverage"], "unstable": s["unstable"], "censored": s["censored"],
        "cand_found_cells": sum(1 for x in cells if x["cand"]["found"] == len(x["cand"]["walls_s"]) and x["cand"]["found"] > 0),
        "ref_found_cells": sum(1 for x in cells if x["ref"]["found"] == len(x["ref"]["walls_s"]) and x["ref"]["found"] > 0),
        "cells": len(cells),
        "candidate_threads": s["candidate_threads"],
        "cand_threads_seen": sorted({x.get("config_threads") for x in rows if x["side"] == "cand"}, key=str),
        "max_wall_s": max(x["wall_s"] for x in rows),
        "claims": len(c["candidate"]) + len(c["reference"]),
        "claims_accepted": all(x["ours"] is True and x["theirs"] is True for x in c["candidate"])
                           and all(x["verdict"] is True for x in c["reference"]),
    }
    if "bands" in s:
        out["bands"] = {k: {kk: v.get(kk) for kk in ("count", "W", "N", "P")} for k, v in s["bands"].items()}
    return out
R = {n: row(n) for n in ("goal-strong", "goal-held-out", "guard", "best-strong", "best-held-out")}
st = load("stress-best.json")["summary"]
eq = load("equal-threads-8.json")
stable = [cid for cid, c in eq["cells"].items()
          if c["sides"]["m8t"]["spread"] < 0.20 and all(c["sides"][s]["found"] == eq["repeats"] for s in ("m8t", "d8"))]
g = lambda ids: round(math.exp(sum(math.log(eq["cells"][i]["sides"]["d8"]["ratio_to_first"]) for i in ids) / len(ids)), 4)
eq_res = {"stable_cells": len(stable), "geomean_stable": g(stable), "geomean_all": g(list(eq["cells"])),
          "threads_seen_d8": sorted({x.get("threads") for x in eq["runs"] if x["side"] == "d8"}, key=str)}
idn, rep = load("identity/identity-close.json")["expect"], load("identity/repeat-close.json")["repeat"]
build = load("builds/close.json")
claims_total = sum(r["claims"] for r in R.values())
gate1 = {"claims": claims_total, "claims_accepted": all(r["claims_accepted"] for r in R.values()),
         "stress_runs": st["runs"], "stress_found": st["found"], "stress_accepted_both": st["accepted_both"],
         "stress_vetoes": st["vetoes"], "stress_panics": st["panics"], "stress_overruns": st["overruns"],
         "stress_stalls": st["stalls"], "stress_nonzero_exit": st["nonzero_exit"], "stress_max_wall_s": st["max_wall_s"],
         "rows_max_wall_s": max(r["max_wall_s"] for r in R.values())}
gate1["pass"] = (gate1["claims_accepted"] and st["vetoes"] == 0 and st["panics"] == 0 and st["overruns"] == 0
                 and claims_total + st["accepted_both"] >= 75 and gate1["rows_max_wall_s"] <= CAP + 1
                 and st["max_wall_s"] <= CAP + 1)
gate2 = {"binary_sha256": build["binary_sha256"], "tree_v1": f'{idn["matched"]}/{idn["total"]}',
         "repeat_identical": all(c["identical"] and c["proof_bytes_identical"] for c in rep["cells"].values()),
         "identity_sha256": [idn["binary_sha256"], rep["binary_sha256"]]}
gate2["pass"] = (build["binary_sha256"] == want and idn["binary_sha256"] == want == rep["binary_sha256"]
                 and idn["matched"] == idn["total"] == 48 and gate2["repeat_identical"])
one = ("goal-strong", "goal-held-out", "guard")
gate3 = {n: R[n]["cand_threads_seen"] for n in R} | {"stress": st["threads_seen"], "equal8_d8": eq_res["threads_seen_d8"]}
gate3["pass"] = (all(R[n]["cand_threads_seen"] == [1] for n in one)
                 and all(R[n]["cand_threads_seen"] == [8] for n in ("best-strong", "best-held-out"))
                 and st["threads_seen"] == [8] and eq_res["threads_seen_d8"] == [8])
bs, bh = R["best-strong"], R["best-held-out"]
gate4 = {"strong": bs["geomean"], "held_out": bh["geomean"], "delta": round(bh["geomean"] - bs["geomean"], 4),
         "strong_found": f'{bs["cand_found_cells"]} vs {bs["ref_found_cells"]}',
         "held_out_found": f'{bh["cand_found_cells"]} vs {bh["ref_found_cells"]}'}
gate4["pass"] = (bs["geomean"] <= 0.5 and bs["cand_found_cells"] >= bs["ref_found_cells"]
                 and bh["cand_found_cells"] >= bh["ref_found_cells"] and bh["geomean"] - bs["geomean"] <= 0.15)
gs, gh, gd = R["goal-strong"], R["goal-held-out"], R["guard"]
gate5 = {"strong": gs["geomean"], "claimed": gs["claimed"], "found": f'{gs["cand_found_cells"]} vs {gs["ref_found_cells"]}',
         "long": gs["bands"]["long"], "short": gs["bands"]["short"],
         "held_out": gh["geomean"], "held_out_found": f'{gh["cand_found_cells"]} vs {gh["ref_found_cells"]}',
         "guard": gd["geomean"]}
gate5["confirms_item1"] = gs["geomean"] < 1.0 and gs["claimed"] == 20 and gs["cand_found_cells"] >= gs["ref_found_cells"]
gate5["held_out_pass"] = gh["cand_found_cells"] >= gh["ref_found_cells"] and gh["geomean"] <= gs["geomean"] + 0.15
gate5["guard_pass"] = gd["geomean"] <= 1.05
res = {"rows": R, "equal_threads_8": eq_res, "gate1": gate1, "gate2": gate2, "gate3": gate3,
       "gate4": gate4, "gate5": gate5}
(m / "gates.json").write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps({k: v for k, v in res.items() if k != "rows"}, indent=2))
PY
    echo "rc=$?"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
