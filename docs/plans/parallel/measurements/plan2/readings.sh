#!/usr/bin/env bash
# parallel plan2 readings, in plan order, one process at a time.
# Usage: readings.sh STEP...   (steps: env r1 r3 r4 r2 r5)
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/parallel/measurements/plan2
PRE=/tmp/470M1-bins/pre/470MI
FINAL=/tmp/470M1-bins/final/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
ROW=(python3 bench/run_bench.py --mode row --guide model --threads 1)
mkdir -p "$M/identity" "$M/builds"

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    cp /tmp/470M1-bins/pre/build.json "$M/builds/pre.json"
    cp /tmp/470M1-bins/final/build.json "$M/builds/final.json"
    python3 - "$M/env.json" "$PROVARI" <<'PY'
import json, os, platform, subprocess, sys
from pathlib import Path
def sh(*a):
    return subprocess.run(a, capture_output=True, text=True).stdout.strip()
cg = Path("/sys/fs/cgroup/cpu.max")
env = {
    "host": platform.node(), "platform": platform.platform(),
    "machine": platform.machine(), "cpus_online": os.cpu_count(),
    "affinity": sorted(os.sched_getaffinity(0)), "nproc": int(sh("nproc")),
    "cgroup_cpu_max": cg.read_text().strip() if cg.exists() else None,
    "mem_total_kb": int(next(l.split()[1] for l in open("/proc/meminfo") if l.startswith("MemTotal"))),
    "rustc": sh("rustc", "--version"),
    "provari_version": sh(sys.argv[2], "--version").splitlines(),
    "pmu_instructions_u": "unsupported (no PMU in this VM)",
    "pins": {"single_thread": "taskset -c 1 (driver and both sides)",
             "threaded": "taskset -c 0-3"},
}
# available_parallelism as the product reads it: the default's effective count.
core = json.load(open("bench/corpus.json"))["core"]["fen"]
for label, pin in (("unpinned", []), ("taskset_0_3", ["taskset", "-c", "0-3"]),
                   ("taskset_1", ["taskset", "-c", "1"])):
    out = sh(*pin, "/tmp/470M1-bins/final/470MI", "prove", core, "--evals", "1000", "--json")
    env.setdefault("available_parallelism", {})[label] = json.loads(out.splitlines()[-1])["config"]["threads"]
env["P"] = env["available_parallelism"]["unpinned"]
Path(sys.argv[1]).write_text(json.dumps(env, indent=2) + "\n")
print(json.dumps(env["available_parallelism"]))
PY
    ;;
  r1)
    python3 bench/identity.py --bin "$FINAL" --expect bench/golden/tree-v1.json --cpu 1 --out "$M/identity/identity-final.json"; echo "rc=$?"
    python3 bench/identity.py --bin "$FINAL" --repeat bench/sets/guard.json --cpu 1 --out "$M/identity/repeat-final.json"; echo "rc=$?"
    python3 bench/identity.py --bin "$PRE" --repeat bench/sets/guard.json --cpu 1 --out "$M/identity/repeat-pre.json"; echo "rc=$?"
    ;;
  r3)
    taskset -c 0-3 "${ROW[@]}" --set bench/sets/best-v1.json --tablebases "$TB" --repeats 5 \
      --bin "$FINAL" --candidate-defaults --candidate-bundled --claim --out "$M/best-strong"; echo "rc=$?"
    taskset -c 0-3 "${ROW[@]}" --set bench/sets/best-v1.json --split held-out --tablebases "$TB" --repeats 5 \
      --bin "$FINAL" --candidate-defaults --candidate-bundled --claim --out "$M/best-held-out"; echo "rc=$?"
    python3 bench/ab.py --side m4t "$PROVARI" --side t4 "$FINAL" \
      --side-args m4t "--guide model --seed 0 --threads 4 --tablebases $TB" --side-args t4 "--threads 4" \
      --cells bench/sets/best-v1.json:strong --repeats 5 --cpu 0-3 --out "$M/equal-threads.json" \
      -- --seconds 10 --memory 192 --json; echo "rc=$?"
    ;;
  r4)
    python3 bench/stress.py --bin "$FINAL" --cells bench/sets/best-v1.json:all --repeats 10 --cpu 0-3 \
      --proofs /tmp/470M1-stress/best --out "$M/stress-best.json"; echo "rc=$?"
    python3 bench/stress.py --bin "$FINAL" --cells 18985b7b1ff9 --repeats 50 --cpu 0-3 \
      --proofs /tmp/470M1-stress/18985 --out "$M/stress-18985.json"; echo "rc=$?"
    ;;
  r2)
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 3 --bin "$FINAL" \
      --candidate-defaults --candidate-bundled --candidate-threads 1 --claim --out "$M/goal-strong"; echo "rc=$?"
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --split held-out --tablebases "$TB" --repeats 3 --bin "$FINAL" \
      --candidate-defaults --candidate-bundled --candidate-threads 1 --claim --out "$M/goal-held-out"; echo "rc=$?"
    taskset -c 1 python3 bench/run_bench.py --mode row --set bench/sets/guard.json --guide hand --threads 1 \
      --candidate-guide hand --candidate-bundled --candidate-threads 1 --bin "$FINAL" --claim --out "$M/guard"; echo "rc=$?"
    taskset -c 1 "${ROW[@]}" --set bench/sets/matched-v1.json --repeats 3 --bin "$FINAL" \
      --candidate-defaults --candidate-bundled --candidate-threads 1 --claim --out "$M/matched-strong"; echo "rc=$?"
    ;;
  r5)
    for n in 16 64; do
      python3 bench/stress.py --bin "$FINAL" --cells core 4445 e026 --threads "$n" --repeats 3 --cpu 0-3 \
        --proofs "/tmp/470M1-stress/t$n" --out "$M/stress-t$n.json"; echo "rc=$?"
    done
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
