#!/usr/bin/env bash
# solo plan4 readings on the 8-core host, in plan order, one process at a time.
# Plan 3's readings.sh with repeats sized per band (design 2): 5 on the 7
# short cells, 20 on the other 13.
# Usage: readings.sh STEP...
#   steps: env build-base build-mixed aa ab pvr-unclaimed gates build-final stress rows
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/solo/measurements/plan4
P2=docs/plans/solo/measurements/plan2
P3=docs/plans/solo/measurements/plan3
BINS=/tmp/470M1-bins
BASE=$BINS/base/470MI
MIXED=$BINS/mixed-patch/470MI
FINAL=$BINS/final/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
ROW=(python3 bench/run_bench.py --mode row --guide model --threads 1)
# The keep-rule shape: candidate defaults with --threads 1, base vs cand.
CAND=(--candidate-defaults --candidate-bundled --candidate-threads 1)
# Design 2, pre-registered: plan 3's A/A base medians under 0.2 s get 5.
SHORT=(1eb80b92f92c 4445f150cfad 4610032faa96 9a8566095b1f ae8763570b09 c5809c3fdba1 e026f93c8241)
PER=(--repeats 20)
for c in "${SHORT[@]}"; do PER+=(--cell-repeats "$c=5"); done
mkdir -p "$M/builds"

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    # plan 2's env step, unchanged apart from the output path.
    awk '/<<.PY.$/ {f=1; next} f && /^PY$/ {exit} f' "$P2/readings.sh" \
      | python3 - "$M/env.json" "$PROVARI" "$BASE"; echo "rc=$?"
    ;;
  build-base)
    scripts/build_bin.sh base HEAD >/dev/null && cp "$BINS/base/build.json" "$M/builds/base.json"; echo "rc=$?"
    ;;
  build-mixed)
    scripts/build_bin.sh mixed-patch HEAD "$P3/mixed.patch" >/dev/null \
      && cp "$BINS/mixed-patch/build.json" "$M/builds/mixed-patch.json"; echo "rc=$?"
    ;;
  aa)
    taskset -c 1 "${ROW[@]}" --side cand --baseline-bin "$BASE" --bin "$BASE" \
      --set bench/sets/goal-v1.json --tablebases "$TB" "${PER[@]}" "${CAND[@]}" --claim \
      --out "$M/aa"; echo "rc=$?"
    ;;
  ab)
    taskset -c 1 "${ROW[@]}" --side cand --baseline-bin "$BASE" --bin "$MIXED" \
      --set bench/sets/goal-v1.json --tablebases "$TB" "${PER[@]}" "${CAND[@]}" --claim \
      --out "$M/ab"; echo "rc=$?"
    # .pvr bytes: base's claim proofs (A/A) against mixed's (A/B), every cell.
    python3 - "$M/aa/proofs/candidate" "$M/ab/proofs/candidate" "$M/pvr-bytes.json" <<'PY'
import hashlib, json, sys
from pathlib import Path
a, b, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
h = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
names = sorted({p.name for p in a.glob("*.pvr")} | {p.name for p in b.glob("*.pvr")})
cells = {n: (a / n).is_file() and (b / n).is_file() and h(a / n) == h(b / n) for n in names}
res = {"cells": len(names), "equal": sum(cells.values()), "differ": [n for n, ok in cells.items() if not ok]}
out.write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps(res))
sys.exit(0 if not res["differ"] else 1)
PY
    echo "rc=$?"
    ;;
  pvr-unclaimed)
    # Plan 3's one-off: a cell without a claim proof on both sides gets one
    # proof run on each binary; both checkers read it; bytes are compared.
    python3 - "$M" "$BASE" "$MIXED" "$PROVARI" <<'PY'
import hashlib, json, subprocess, sys
from pathlib import Path
m, base, mixed, provari = Path(sys.argv[1]), *sys.argv[2:5]
h = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
def valid(argv):
    done = subprocess.run(argv, capture_output=True, text=True)
    for line in reversed((done.stdout + done.stderr).splitlines()):
        if line.startswith("{"):
            return json.loads(line).get("valid")
aa = json.loads((m / "aa/summary.json").read_text())["cells"]
ab = json.loads((m / "ab/summary.json").read_text())["cells"]
fens = {c["id"]: c["fen"] for c in aa}
pa, pb = m / "aa/proofs/candidate", m / "ab/proofs/candidate"
todo = sorted(c for c in fens if not ((pa / f"{c}.pvr").is_file() and (pb / f"{c}.pvr").is_file()))
tmp = Path("/tmp/470M1-plan4/pvr-unclaimed"); tmp.mkdir(parents=True, exist_ok=True)
res = {"unclaimed": {}}
for cid in todo:
    rec = {}
    for name, binary in (("base", base), ("mixed", mixed)):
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
    shas = {rec["base"]["proof_sha256"], rec["mixed"]["proof_sha256"]} | {
        rec[k] for k in ("aa_claim_sha256", "ab_claim_sha256") if k in rec}
    rec["equal"] = None not in shas and len(shas) == 1
    rec["accepted"] = all(rec[n][k] is True for n in ("base", "mixed") for k in ("ours", "provari"))
    res["unclaimed"][cid] = rec
res["all_equal"] = all(r["equal"] for r in res["unclaimed"].values())
res["all_accepted"] = all(r["accepted"] for r in res["unclaimed"].values())
(m / "pvr-unclaimed.json").write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps(res, indent=2))
sys.exit(0 if res["all_equal"] and res["all_accepted"] else 1)
PY
    echo "rc=$?"
    ;;
  gates)
    # Gates 1, 3 (counters, mate), 5 and 6 from the two rows; no new runs.
    python3 - "$M" <<'PY'
import json, math, sys
from pathlib import Path
m = Path(sys.argv[1])
def row(name):
    s = json.loads((m / name / "summary.json").read_text())
    c = json.loads((m / name / "claims.json").read_text())["candidate"]
    cells = s["cells"]
    meds = [c_["cand"]["median_wall_s"] / c_["base"]["median_wall_s"] for c_ in cells]
    return {
        "coverage": s["coverage"], "geomean": s["geomean"], "unstable": s["unstable"],
        "censored": s["censored"],
        "bands": {k: {"count": v["count"], "W": v["W"]} for k, v in s["bands"].items()},
        "all_medians_geomean": round(math.exp(sum(map(math.log, meds)) / len(meds)), 4),
        "short7_medians_geomean": round(math.exp(sum(math.log(c_["cand"]["median_wall_s"] / c_["base"]["median_wall_s"])
            for c_ in cells if c_["base"]["median_wall_s"] < 0.2) / sum(1 for c_ in cells if c_["base"]["median_wall_s"] < 0.2)), 4),
        "max_base_spread": max(c_["base"]["spread"] for c_ in cells),
        "found": {c_["id"]: [c_["base"]["found"], c_["cand"]["found"]] for c_ in cells},
        "counters_identical": all(c_["counters_identical"] is True for c_ in cells),
        "mate_equal": all(c_["base"]["mate"] == c_["cand"]["mate"] for c_ in cells),
        "claims": len(c), "claims_accepted": all(x["ours"] is True and x["theirs"] is True for x in c),
    }
aa, ab = row("aa"), row("ab")
lw, sw = aa["bands"]["long"]["W"], aa["bands"]["short"]["W"]
gate5 = {"long_W": lw, "short_W": sw, "unstable": len(aa["unstable"]),
         "pass": abs(lw - 1) <= 0.004 and abs(sw - 1) <= 0.02 and len(aa["unstable"]) <= 5}
l6 = ab["bands"]["long"]["W"]
rest = (ab["geomean"] <= 0.99 and ab["coverage"] == "20/20" and not ab["unstable"]
        and ab["counters_identical"])
gate6 = {"geomean": ab["geomean"], "coverage": ab["coverage"], "unstable": ab["unstable"],
         "counters_identical": ab["counters_identical"], "long_W": l6,
         "pass_strict": rest and l6 <= 1.005, "pass_q11": rest and 1.005 < l6 <= 1.01}
gate6["adopt"] = gate6["pass_strict"] or gate6["pass_q11"]
res = {"aa": aa, "ab": ab, "gate1_rows": aa["claims_accepted"] and ab["claims_accepted"],
       "gate3_counters": ab["counters_identical"] and ab["mate_equal"], "gate5": gate5, "gate6": gate6}
(m / "gates.json").write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps(res, indent=2))
PY
    echo "rc=$?"
    ;;
  build-final)
    scripts/build_bin.sh final worktree >/dev/null && cp "$BINS/final/build.json" "$M/builds/final.json"; echo "rc=$?"
    ;;
  stress)
    # Threaded claims on the landed binary, defaults (all cores), unpinned.
    python3 bench/stress.py --bin "$FINAL" --cells 4610 3f93 dfc0 --repeats 5 \
      --proofs /tmp/470M1-stress/solo4 --out "$M/stress.json"; echo "rc=$?"
    ;;
  rows)
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 3 --bin "$FINAL" \
      "${CAND[@]}" --claim --out "$M/goal-strong"; echo "rc=$?"
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --split held-out --tablebases "$TB" --repeats 3 \
      --bin "$FINAL" "${CAND[@]}" --claim --out "$M/goal-held-out"; echo "rc=$?"
    taskset -c 1 python3 bench/run_bench.py --mode row --set bench/sets/guard.json --guide hand --threads 1 \
      --candidate-guide hand --candidate-bundled --candidate-threads 1 --bin "$FINAL" --claim \
      --out "$M/guard"; echo "rc=$?"
    python3 bench/decompose.py "$M/goal-strong" --out "$M/decompose.json" >/dev/null; echo "rc=$?"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
