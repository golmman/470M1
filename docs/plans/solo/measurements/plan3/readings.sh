#!/usr/bin/env bash
# solo plan3 readings on the 8-core host, in plan order, one process at a time.
# Usage: readings.sh STEP...
#   steps: env build-base build-mixed startup hugepages ab3 tree aa ab rows
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/solo/measurements/plan3
P2=docs/plans/solo/measurements/plan2
BINS=/tmp/470M1-bins
BASE=$BINS/base/470MI
BORROW=$BINS/borrow/470MI
MIXED=$BINS/mixed/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
ROW=(python3 bench/run_bench.py --mode row --guide model --threads 1)
# The keep-rule shape: candidate defaults with --threads 1, base vs cand.
CAND=(--candidate-defaults --candidate-bundled --candidate-threads 1)
ONE="--threads 1 --memory 192"
mkdir -p "$M/builds" "$M/identity" "$M/startup" "$M/mechanism"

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
    # The product change as one patch: tracked edits plus the new files.
    { git diff HEAD -- crates src tests PROVENANCE.md
      git ls-files -o --exclude-standard -- crates src tests | while read -r f; do
        git diff --no-index -- /dev/null "$f"; done; } > "$M/mixed.patch"
    scripts/build_bin.sh mixed worktree >/dev/null && cp "$BINS/mixed/build.json" "$M/builds/mixed.json"; echo "rc=$?"
    scripts/build_bin.sh mixed-patch HEAD "$M/mixed.patch" >/dev/null \
      && cp "$BINS/mixed-patch/build.json" "$M/builds/mixed-patch.json"; echo "rc=$?"
    ;;
  startup)
    # 3(a), gate 4: one thread (the headline's shape); base2 is base again.
    python3 bench/ab.py --side base "$BASE" --side base2 "$BASE" --side mixed "$MIXED" \
      --side-args base "$ONE" --side-args base2 "$ONE" --side-args mixed "$ONE" \
      --cells e026f93c8241 4445f150cfad --repeats 20 --cpu 1 --out "$M/startup/threads1.json" \
      -- --seconds 10 --json; echo "rc=$?"
    # Diagnostic: the user's defaults on this host (8 threads, 192 MB).
    python3 bench/ab.py --side base "$BASE" --side base2 "$BASE" --side mixed "$MIXED" \
      --side-args base "--threads 8" --side-args base2 "--threads 8" --side-args mixed "--threads 8" \
      --cells e026f93c8241 4445f150cfad --repeats 20 --cpu 0-7 --out "$M/startup/defaults.json" \
      -- --seconds 10 --json; echo "rc=$?"
    ;;
  hugepages)
    # 3(b), one-off (no tool reads a live process's mappings, PD22):
    # AnonHugePages of a running dfc0 search at 1 s, 3 interleaved runs a side.
    python3 - "$M/mechanism/hugepages.json" "$BASE" "$MIXED" <<'PY'
import json, re, statistics, subprocess, sys, time
from pathlib import Path
out, sides = Path(sys.argv[1]), {"base": sys.argv[2], "mixed": sys.argv[3]}
cell = next(c for c in json.load(open("bench/sets/goal-v1.json"))["cells"] if c["id"] == "dfc0cc9f9cf8")
def kb(text, key):
    return int(re.search(rf"^{key}:\s+(\d+) kB", text, re.M).group(1))
runs = {name: [] for name in sides}
for _ in range(3):
    for name, binary in sides.items():
        cmd = ["taskset", "-c", "1", binary, "prove", cell["fen"], "--threads", "1",
               "--memory", "192", "--seconds", "10", "--json"]
        proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        time.sleep(1.0)
        rollup = Path(f"/proc/{proc.pid}/smaps_rollup").read_text()
        result = json.loads(proc.communicate()[0].splitlines()[-1])
        runs[name].append({"anon_huge_kb": kb(rollup, "AnonHugePages"), "rss_kb": kb(rollup, "Rss"),
                           "anonymous_kb": kb(rollup, "Anonymous"), "found": result.get("found"),
                           "nodes": result.get("nodes"), "ms": result.get("ms")})
res = {"cell": cell["id"], "sample_at_s": 1.0, "runs": runs,
       "median_anon_huge_kb": {n: statistics.median(r["anon_huge_kb"] for r in v) for n, v in runs.items()}}
res["gate_4b"] = res["median_anon_huge_kb"]["mixed"] >= res["median_anon_huge_kb"]["base"] - 4096
out.write_text(json.dumps(res, indent=2) + "\n")
print(json.dumps(res, indent=2))
PY
    echo "rc=$?"
    ;;
  ab3)
    # 3(c): the copy mid-search, against both ends.
    python3 bench/ab.py --side base "$BASE" --side borrow "$BORROW" --side mixed "$MIXED" \
      --side-args base "$ONE" --side-args borrow "$ONE" --side-args mixed "$ONE" \
      --cells 4610032faa96 3f93a07c874f dfc0cc9f9cf8 --repeats 10 --cpu 1 \
      --out "$M/mechanism/ab3.json" -- --seconds 10 --json; echo "rc=$?"
    ;;
  tree)
    python3 bench/identity.py --bin "$MIXED" --expect bench/golden/tree-v1.json --cpu 1 \
      --out "$M/identity/identity-mixed.json"; echo "rc=$?"
    python3 bench/identity.py --bin "$MIXED" --repeat bench/sets/guard.json --cpu 1 \
      --out "$M/identity/repeat-mixed.json"; echo "rc=$?"
    python3 bench/identity.py --bin "$BASE" --repeat bench/sets/guard.json --cpu 1 \
      --out "$M/identity/repeat-base.json"; echo "rc=$?"
    python3 - "$M/identity" <<'PY'
import json, sys
from pathlib import Path
d = Path(sys.argv[1])
a = json.loads((d / "repeat-base.json").read_text())["repeat"]["cells"]
b = json.loads((d / "repeat-mixed.json").read_text())["repeat"]["cells"]
keys = ("found", "mate", "nodes", "child_evals", "expansions", "proof_sha256")
cells = {c: all(a[c]["runs"][0].get(k) == b[c]["runs"][0].get(k) for k in keys) for c in a}
out = {"keys": keys, "equal": cells, "all_equal": set(a) == set(b) and all(cells.values())}
(d / "base-vs-mixed.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps(out))
sys.exit(0 if out["all_equal"] else 1)
PY
    echo "rc=$?"
    ;;
  aa)
    taskset -c 1 "${ROW[@]}" --side cand --baseline-bin "$BASE" --bin "$BASE" \
      --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 10 "${CAND[@]}" --claim \
      --out "$M/aa"; echo "rc=$?"
    ;;
  ab)
    taskset -c 1 "${ROW[@]}" --side cand --baseline-bin "$BASE" --bin "$MIXED" \
      --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 10 "${CAND[@]}" --claim \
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
  rows)
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 3 --bin "$MIXED" \
      "${CAND[@]}" --claim --out "$M/goal-strong"; echo "rc=$?"
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --split held-out --tablebases "$TB" --repeats 3 \
      --bin "$MIXED" "${CAND[@]}" --claim --out "$M/goal-held-out"; echo "rc=$?"
    taskset -c 1 python3 bench/run_bench.py --mode row --set bench/sets/guard.json --guide hand --threads 1 \
      --candidate-guide hand --candidate-bundled --candidate-threads 1 --bin "$MIXED" --claim \
      --out "$M/guard"; echo "rc=$?"
    python3 bench/decompose.py "$M/goal-strong" --out "$M/decompose.json" >/dev/null; echo "rc=$?"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
