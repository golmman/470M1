#!/usr/bin/env bash
# solo plan2 readings on the 8-core host, in plan order, one process at a time.
# Usage: readings.sh STEP...
#   steps: env build-base build-borrow startup tree aa ab rows
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/solo/measurements/plan2
BINS=/tmp/470M1-bins
BASE=$BINS/base/470MI
BORROW=$BINS/borrow/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
ROW=(python3 bench/run_bench.py --mode row --guide model --threads 1)
# The keep-rule shape: candidate defaults with --threads 1, base vs cand.
CAND=(--candidate-defaults --candidate-bundled --candidate-threads 1)
mkdir -p "$M/builds" "$M/identity" "$M/startup"

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    python3 - "$M/env.json" "$PROVARI" "$BASE" <<'PY'
import json, os, platform, shutil, subprocess, sys
from pathlib import Path
def sh(*a):
    return subprocess.run(a, capture_output=True, text=True).stdout.strip()
def read(p):
    p = Path(p)
    return p.read_text().strip() if p.exists() else None
cg = Path("/sys/fs/cgroup/cpu.max")
tmp = shutil.disk_usage("/tmp")
tunables = sh("/lib/ld-linux-aarch64.so.1", "--list-tunables").splitlines()
env = {
    "host": platform.node(), "platform": platform.platform(),
    "machine": platform.machine(), "cpus_online": os.cpu_count(),
    "affinity": sorted(os.sched_getaffinity(0)), "nproc": int(sh("nproc")),
    "cgroup_cpu_max": cg.read_text().strip() if cg.exists() else None,
    "mem_total_kb": int(next(l.split()[1] for l in open("/proc/meminfo") if l.startswith("MemTotal"))),
    "page_size": int(sh("getconf", "PAGESIZE")),
    "thp_enabled": read("/sys/kernel/mm/transparent_hugepage/enabled"),
    "thp_defrag": read("/sys/kernel/mm/transparent_hugepage/defrag"),
    "glibc": sh("ldd", "--version").splitlines()[0],
    "glibc_malloc_tunables": [t.strip() for t in tunables if "glibc.malloc.hugetlb" in t],
    "tmp_used_bytes": tmp.used, "tmp_total_bytes": tmp.total,
    "oracle_root": os.path.realpath("/tmp/470M1-oracle"),
    "rustc": sh("rustc", "--version"),
    "provari_version": sh(sys.argv[2], "--version").splitlines(),
    "provari_sha256": sh("sha256sum", sys.argv[2]).split()[0],
    "pmu_instructions_u": "unsupported (no PMU in this VM)",
    "pins": {"single_thread": "taskset -c 1 (driver and both sides)",
             "defaults_startup": "ab.py --cpu 0-7, --threads 8 (the default here)"},
}
core = json.load(open("bench/corpus.json"))["core"]["fen"]
for label, pin in (("unpinned", []), ("taskset_1", ["taskset", "-c", "1"])):
    out = sh(*pin, sys.argv[3], "prove", core, "--evals", "1000", "--json")
    env.setdefault("available_parallelism", {})[label] = json.loads(out.splitlines()[-1])["config"]["threads"]
Path(sys.argv[1]).write_text(json.dumps(env, indent=2) + "\n")
print(json.dumps(env, indent=2))
PY
    ;;
  build-base)
    scripts/build_bin.sh base HEAD >/dev/null && cp "$BINS/base/build.json" "$M/builds/base.json"; echo "rc=$?"
    ;;
  build-borrow)
    scripts/build_bin.sh borrow worktree >/dev/null && cp "$BINS/borrow/build.json" "$M/builds/borrow.json"; echo "rc=$?"
    ;;
  startup)
    # Gate 4 reads the one-thread arm (the headline's shape) on e026; base2
    # is the same binary as base, interleaved with both: the A/A.
    python3 bench/ab.py --side base "$BASE" --side base2 "$BASE" --side borrow "$BORROW" \
      --side-args base "--threads 1 --memory 192" --side-args base2 "--threads 1 --memory 192" \
      --side-args borrow "--threads 1 --memory 192" \
      --cells e026f93c8241 4445f150cfad --repeats 20 --cpu 1 --out "$M/startup/threads1.json" \
      -- --seconds 10 --json; echo "rc=$?"
    # Diagnostic: the user's defaults on this host (8 threads, 192 MB).
    python3 bench/ab.py --side base "$BASE" --side base2 "$BASE" --side borrow "$BORROW" \
      --side-args base "--threads 8" --side-args base2 "--threads 8" --side-args borrow "--threads 8" \
      --cells e026f93c8241 4445f150cfad --repeats 20 --cpu 0-7 --out "$M/startup/defaults.json" \
      -- --seconds 10 --json; echo "rc=$?"
    ;;
  tree)
    python3 bench/identity.py --bin "$BORROW" --expect bench/golden/tree-v1.json --cpu 1 \
      --out "$M/identity/identity-borrow.json"; echo "rc=$?"
    python3 bench/identity.py --bin "$BORROW" --repeat bench/sets/guard.json --cpu 1 \
      --out "$M/identity/repeat-borrow.json"; echo "rc=$?"
    python3 bench/identity.py --bin "$BASE" --repeat bench/sets/guard.json --cpu 1 \
      --out "$M/identity/repeat-base.json"; echo "rc=$?"
    python3 - "$M/identity" <<'PY'
import json, sys
from pathlib import Path
d = Path(sys.argv[1])
a = json.loads((d / "repeat-base.json").read_text())["repeat"]["cells"]
b = json.loads((d / "repeat-borrow.json").read_text())["repeat"]["cells"]
keys = ("found", "mate", "nodes", "child_evals", "expansions", "proof_sha256")
cells = {c: all(a[c]["runs"][0].get(k) == b[c]["runs"][0].get(k) for k in keys) for c in a}
out = {"keys": keys, "equal": cells, "all_equal": set(a) == set(b) and all(cells.values())}
(d / "base-vs-borrow.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps(out))
sys.exit(0 if out["all_equal"] else 1)
PY
    echo "rc=$?"
    ;;
  aa)
    taskset -c 1 "${ROW[@]}" --side cand --baseline-bin "$BASE" --bin "$BASE" \
      --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 5 "${CAND[@]}" --claim \
      --out "$M/aa"; echo "rc=$?"
    ;;
  ab)
    taskset -c 1 "${ROW[@]}" --side cand --baseline-bin "$BASE" --bin "$BORROW" \
      --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 5 "${CAND[@]}" --claim \
      --out "$M/ab"; echo "rc=$?"
    # .pvr bytes: base's claim proofs (A/A) against borrow's (A/B), every cell.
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
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 3 --bin "$BORROW" \
      "${CAND[@]}" --claim --out "$M/goal-strong"; echo "rc=$?"
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --split held-out --tablebases "$TB" --repeats 3 \
      --bin "$BORROW" "${CAND[@]}" --claim --out "$M/goal-held-out"; echo "rc=$?"
    taskset -c 1 python3 bench/run_bench.py --mode row --set bench/sets/guard.json --guide hand --threads 1 \
      --candidate-guide hand --candidate-bundled --candidate-threads 1 --bin "$BORROW" --claim \
      --out "$M/guard"; echo "rc=$?"
    python3 bench/decompose.py "$M/goal-strong" --out "$M/decompose.json" >/dev/null; echo "rc=$?"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
