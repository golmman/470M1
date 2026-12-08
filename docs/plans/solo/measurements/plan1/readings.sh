#!/usr/bin/env bash
# solo plan1 readings on the 8-core host, in plan order, one process at a time.
# Usage: readings.sh STEP...   (steps: env build reading profile files startup fixed callgrind census report)
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/solo/measurements/plan1
BINS=/tmp/470M1-bins
FINAL=$BINS/solo1/470MI
OURS_LT=$BINS/solo1-lt/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
PROVARI_SRC=/tmp/470M1-oracle/provari
LT_ROOT=/var/tmp/470M1-solo1
PROVARI_LT=$LT_ROOT/provari-lt/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
RAW=$LT_ROOT/raw
# The 12 long cells (provari >= 0.5 s) of parallel plan 3's goal-strong row.
LONG="1051b3d28a27 18985b7b1ff9 1afa6ba696a7 61e7a0c5244b 69b38a99ef0a 889610a7f3d7 8ac94bdaadd9 b9a7ed7eb368 c2bf494a61e0 db6a741c723f dd3f89766a40 dfc0cc9f9cf8"
mkdir -p "$M/builds" "$LT_ROOT" "$RAW"

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    python3 - "$M/env.json" "$PROVARI" "$BINS/final/470MI" <<'PY'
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
    "provari_sha256": sh("sha256sum", sys.argv[2]).split()[0],
    "final_c344687_sha256": sh("sha256sum", sys.argv[3]).split()[0],
    "perf": sh("perf", "--version"), "valgrind": sh("valgrind", "--version"),
    "perf_event_paranoid": Path("/proc/sys/kernel/perf_event_paranoid").read_text().strip(),
    "pmu_instructions_u": sh("sh", "-c", "perf stat -e instructions:u true 2>&1 | grep -c 'not supported'") != "0"
        and "unsupported (no PMU in this VM)" or "supported",
    "pins": {"single_thread": "taskset -c 1 (driver and both sides)",
             "perf": "perf unpinned, the profiled process under taskset -c 1"},
}
core = json.load(open("bench/corpus.json"))["core"]["fen"]
for label, pin in (("unpinned", []), ("taskset_1", ["taskset", "-c", "1"])):
    out = sh(*pin, sys.argv[3], "prove", core, "--evals", "1000", "--json")
    env.setdefault("available_parallelism", {})[label] = json.loads(out.splitlines()[-1])["config"]["threads"]
Path(sys.argv[1]).write_text(json.dumps(env, indent=2) + "\n")
print(json.dumps(env, indent=2))
PY
    ;;
  build)
    scripts/build_bin.sh solo1 HEAD >/dev/null && cp "$BINS/solo1/build.json" "$M/builds/solo1.json"; echo "rc=$?"
    CARGO_PROFILE_RELEASE_DEBUG=line-tables-only scripts/build_bin.sh solo1-lt HEAD >/dev/null \
      && cp "$BINS/solo1-lt/build.json" "$M/builds/solo1-lt.json"; echo "rc=$?"
    test "$(git -C "$PROVARI_SRC" rev-parse HEAD)" = b87d179c01ef8eae92a8ae93e4ca8b3df924dd71 || { echo "provari source moved"; exit 1; }
    CARGO_PROFILE_RELEASE_DEBUG=line-tables-only CARGO_TARGET_DIR=$LT_ROOT/provari-lt \
      cargo build --release --locked --features bundled --manifest-path "$PROVARI_SRC/Cargo.toml"; echo "rc=$?"
    test -z "$(git -C "$PROVARI_SRC" status --porcelain)" || echo "WARNING: oracle source tree is dirty"
    python3 - "$M/builds/provari-lt.json" "$PROVARI_LT" "$PROVARI" <<'PY'
import hashlib, json, subprocess, sys
from pathlib import Path
out, lt, oracle = sys.argv[1:]
h = lambda p: hashlib.sha256(Path(p).read_bytes()).hexdigest()
Path(out).write_text(json.dumps({
    "name": "provari-lt", "commit": "b87d179c01ef8eae92a8ae93e4ca8b3df924dd71",
    "command": "CARGO_PROFILE_RELEASE_DEBUG=line-tables-only cargo build --release --locked --features bundled",
    "binary": lt, "binary_sha256": h(lt), "binary_bytes": Path(lt).stat().st_size,
    "oracle_sha256": h(oracle),
    "version": subprocess.run([lt, "--version"], capture_output=True, text=True).stdout.strip(),
}, indent=2) + "\n")
print(Path(out).read_text())
PY
    ;;
  reading)
    taskset -c 1 python3 bench/run_bench.py --mode row --guide model --threads 1 \
      --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 3 --bin "$FINAL" \
      --candidate-defaults --candidate-bundled --candidate-threads 1 --claim --out "$M/goal-strong"; echo "rc=$?"
    ;;
  profile)
    mkdir -p "$M/profile"
    python3 bench/profile.py record --side ref "$PROVARI_LT" provari --side cand "$OURS_LT" ours \
      --side-args ref "--guide model --seed 0 --threads 1 --tablebases $TB" --side-args cand "--threads 1" \
      --cells $LONG --repeats 3 --min-samples 8000 --max-repeats 6 --freq 4000 --cpu 1 \
      --raw "$RAW/long" --out "$M/profile/long.json" -- --seconds 10 --memory 192 --json; echo "rc=$?"
    ;;
  files)
    python3 bench/profile.py record --side ref "$PROVARI_LT" provari --side cand "$OURS_LT" ours \
      --side-args ref "--guide model --seed 0 --threads 1 --tablebases $TB" --side-args cand "--threads 1" \
      --cells $LONG --repeats 1 --freq 4000 --cpu 1 \
      --raw "$RAW/files" --out "$M/profile/files.json" -- --seconds 10 --memory 192 --json; echo "rc=$?"
    ;;
  startup)
    mkdir -p "$M/startup"
    python3 bench/ab.py --side m1t "$PROVARI" --side m1 "$PROVARI" --side h1 "$PROVARI" \
      --side ours "$FINAL" --side ours-hand "$FINAL" --side ours-mem1 "$FINAL" \
      --side-args m1t "--guide model --seed 0 --threads 1 --memory 192 --tablebases $TB" \
      --side-args m1 "--guide model --seed 0 --threads 1 --memory 192" \
      --side-args h1 "--guide hand --threads 1 --memory 192" \
      --side-args ours "--threads 1 --memory 192" \
      --side-args ours-hand "--guide hand --threads 1 --memory 192" \
      --side-args ours-mem1 "--threads 1 --memory 1" \
      --cells e026f93c8241 --repeats 20 --cpu 1 --out "$M/startup/arms.json" -- --seconds 10 --json; echo "rc=$?"
    ;;
  fixed)
    python3 bench/profile.py record --side ref "$PROVARI_LT" provari --side cand "$OURS_LT" ours \
      --side-args ref "--guide model --seed 0 --threads 1 --tablebases $TB" --side-args cand "--threads 1" \
      --cells e026f93c8241 --repeats 30 --freq 20000 --cpu 1 --functions 80 \
      --raw "$RAW/fixed" --out "$M/startup/fixed.json" -- --seconds 10 --memory 192 --json; echo "rc=$?"
    ;;
  callgrind)
    python3 bench/profile.py callgrind --side ref "$PROVARI_LT" provari --side cand "$OURS_LT" ours \
      --side-args ref "--guide model --seed 0 --threads 1 --tablebases $TB" --side-args cand "--threads 1" \
      --cells 18985b7b1ff9 61e7a0c5244b db6a741c723f dfc0cc9f9cf8 --cpu 2-7 --functions 80 \
      --raw "$RAW/callgrind" --out "$M/profile/callgrind.json" -- --seconds 600 --memory 192 --json; echo "rc=$?"
    ;;
  census)
    python3 bench/census.py "$M/goal-strong" --bin "$FINAL" --out "$M/census.json"; echo "rc=$?"
    python3 bench/census.py "$M/goal-strong" --bin "$FINAL" --threshold 0 --out "$M/census-all.json"; echo "rc=$?"
    ;;
  report)
    python3 bench/decompose.py "$M/goal-strong" --out "$M/decompose.json" >/dev/null; echo "rc=$?"
    python3 bench/profile.py report --profile "$M/profile/long.json" --fixed "$M/startup/fixed.json" \
      --row "$M/goal-strong" --out "$M/profile/table.json"; echo "rc=$?"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
