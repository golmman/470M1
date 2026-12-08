#!/usr/bin/env bash
# parallel plan3 readings on the 8-core host, in plan order, one process at a time.
# Usage: readings.sh STEP...   (steps: env r1 r2 r3 r4 r5 r6)
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/parallel/measurements/plan3
FINAL=/tmp/470M1-bins/final/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
ROW=(python3 bench/run_bench.py --mode row --guide model --threads 1)
# ab.py appends --threads 1 to a side naming none, so the default side names
# its effective count (8 here); a side's --memory is per side because the
# binary rejects a repeated flag.
AB_SHARED=(-- --seconds 10 --json)
mkdir -p "$M/identity" "$M/builds"

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    cp /tmp/470M1-bins/final/build.json "$M/builds/final.json"
    python3 - "$M/env.json" "$PROVARI" "$FINAL" <<'PY'
import json, os, platform, shutil, subprocess, sys
from pathlib import Path
def sh(*a):
    return subprocess.run(a, capture_output=True, text=True).stdout.strip()
cg = Path("/sys/fs/cgroup/cpu.max")
tmp = shutil.disk_usage("/tmp")
env = {
    "host": platform.node(), "platform": platform.platform(),
    "machine": platform.machine(), "cpus_online": os.cpu_count(),
    "affinity": sorted(os.sched_getaffinity(0)), "nproc": int(sh("nproc")),
    "cgroup_cpu_max": cg.read_text().strip() if cg.exists() else None,
    "mem_total_kb": int(next(l.split()[1] for l in open("/proc/meminfo") if l.startswith("MemTotal"))),
    "tmp_used_bytes": tmp.used, "tmp_total_bytes": tmp.total,
    "oracle_root": os.path.realpath("/tmp/470M1-oracle"),
    "rustc": sh("rustc", "--version"),
    "provari_version": sh(sys.argv[2], "--version").splitlines(),
    "pmu_instructions_u": "unsupported (no PMU in this VM)",
    "pins": {"single_thread": "taskset -c 1 (driver and both sides)",
             "default": "unpinned (8 CPUs)", "four_threads": "taskset -c 0-3"},
    "memory_split_192_10s": {"N<=4": [128, 64], "N=8": [72, 120], "N=8 --memory 336": [128, 208]},
}
core = json.load(open("bench/corpus.json"))["core"]["fen"]
for label, pin in (("unpinned", []), ("taskset_0_3", ["taskset", "-c", "0-3"]),
                   ("taskset_1", ["taskset", "-c", "1"])):
    out = sh(*pin, sys.argv[3], "prove", core, "--evals", "1000", "--json")
    env.setdefault("available_parallelism", {})[label] = json.loads(out.splitlines()[-1])["config"]["threads"]
env["P"] = env["available_parallelism"]["unpinned"]
Path(sys.argv[1]).write_text(json.dumps(env, indent=2) + "\n")
print(json.dumps(env["available_parallelism"]))
PY
    ;;
  r1)
    python3 bench/identity.py --bin "$FINAL" --expect bench/golden/tree-v1.json --cpu 1 --out "$M/identity/identity-final.json"; echo "rc=$?"
    python3 bench/identity.py --bin "$FINAL" --repeat bench/sets/guard.json --cpu 1 --out "$M/identity/repeat-final.json"; echo "rc=$?"
    ;;
  r2)
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 3 --bin "$FINAL" \
      --candidate-defaults --candidate-bundled --candidate-threads 1 --claim --out "$M/goal-strong"; echo "rc=$?"
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --split held-out --tablebases "$TB" --repeats 3 --bin "$FINAL" \
      --candidate-defaults --candidate-bundled --candidate-threads 1 --claim --out "$M/goal-held-out"; echo "rc=$?"
    taskset -c 1 python3 bench/run_bench.py --mode row --set bench/sets/guard.json --guide hand --threads 1 \
      --candidate-guide hand --candidate-bundled --candidate-threads 1 --bin "$FINAL" --claim --out "$M/guard"; echo "rc=$?"
    ;;
  r3)
    "${ROW[@]}" --set bench/sets/best-v1.json --tablebases "$TB" --repeats 5 \
      --bin "$FINAL" --candidate-defaults --candidate-bundled --claim --out "$M/best-strong"; echo "rc=$?"
    "${ROW[@]}" --set bench/sets/best-v1.json --split held-out --tablebases "$TB" --repeats 5 \
      --bin "$FINAL" --candidate-defaults --candidate-bundled --claim --out "$M/best-held-out"; echo "rc=$?"
    ;;
  r4)
    python3 bench/ab.py --side d8 "$FINAL" --side t4 "$FINAL" --side t8m "$FINAL" \
      --side-args d8 "--threads 8 --memory 192" --side-args t4 "--threads 4 --memory 192" \
      --side-args t8m "--threads 8 --memory 336" \
      --cells bench/sets/best-v1.json:strong --repeats 5 --cpu 0-7 --out "$M/scaling.json" \
      "${AB_SHARED[@]}"; echo "rc=$?"
    ;;
  r5)
    python3 bench/ab.py --side m4t "$PROVARI" --side t4 "$FINAL" \
      --side-args m4t "--guide model --seed 0 --threads 4 --tablebases $TB" --side-args t4 "--threads 4" \
      --cells bench/sets/best-v1.json:strong --repeats 5 --cpu 0-3 --out "$M/equal-threads-4.json" \
      -- --seconds 10 --memory 192 --json; echo "rc=$?"
    python3 bench/ab.py --side m8t "$PROVARI" --side d8 "$FINAL" \
      --side-args m8t "--guide model --seed 0 --threads 8 --tablebases $TB" --side-args d8 "--threads 8" \
      --cells bench/sets/best-v1.json:strong --repeats 5 --cpu 0-7 --out "$M/equal-threads-8.json" \
      -- --seconds 10 --memory 192 --json; echo "rc=$?"
    ;;
  r6)
    python3 bench/stress.py --bin "$FINAL" --cells bench/sets/best-v1.json:all --repeats 10 \
      --proofs /tmp/470M1-stress/plan3/best --out "$M/stress-best.json"; echo "rc=$?"
    python3 bench/stress.py --bin "$FINAL" --cells 18985b7b1ff9 --repeats 50 \
      --proofs /tmp/470M1-stress/plan3/18985 --out "$M/stress-18985.json"; echo "rc=$?"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
