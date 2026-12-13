#!/usr/bin/env bash
# speed plan4 readings on host 0aa5dec9aa8f, in plan order, one process at a
# time. Single-thread runs pin CPU 4 (Firestorm; 0-3 are Icestorm here);
# defaults rows pin 0-7.
# Usage: readings.sh STEP...
#   steps: env preflight train builds aa ab guard proofs identity rows gates
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/speed/measurements/plan4
BASE=/tmp/470M1-bins/plan4-base/470MI
CAND=/tmp/470M1-bins/plan4-cand/470MI
NEW=target/release/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
PGO=/tmp/470M1-plan4-pgo
LONG="1051b3d28a27 18985b7b1ff9 1afa6ba696a7 61e7a0c5244b 69b38a99ef0a 889610a7f3d7 8ac94bdaadd9 b9a7ed7eb368 c2bf494a61e0 db6a741c723f dd3f89766a40 dfc0cc9f9cf8"
SHORT="4445f150cfad 4610032faa96 ae8763570b09 c5809c3fdba1"
GUARD="core 1eb80b92f92c db6a741c723f"
mkdir -p "$M/builds" "$M/identity" "$M/aa" "$M/ab" "$M/guard"

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    # Host, pin, oracle and tablebase identity (PD19).
    python3 - "$M/env.json" "$NEW" "$PROVARI" <<'PY'
import hashlib, json, os, platform, subprocess, sys
from pathlib import Path
def sh(*a): return subprocess.run(a, capture_output=True, text=True).stdout.strip()
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
provari = sys.argv[3]
tb = Path("/tmp/470M1-oracle/tablebases/3-4-5/3-4-5.atbw.md5")
cg = Path("/sys/fs/cgroup/cpu.max")
env = {
    "date": sh("date", "-u", "-Iseconds"),
    "host": platform.node(), "platform": platform.platform(),
    "machine": platform.machine(), "cpus_online": os.cpu_count(),
    "affinity": sorted(os.sched_getaffinity(0)), "nproc": int(sh("nproc")),
    "cpu_map": {"0": "Icestorm", "1": "Icestorm", "2": "Icestorm",
                "3": "Icestorm", "4": "Firestorm", "5": "Firestorm",
                "6": "Firestorm", "7": "Firestorm"},
    "cgroup_cpu_max": cg.read_text().strip() if cg.exists() else None,
    "mem_total_kb": int(next(l.split()[1] for l in open("/proc/meminfo")
                             if l.startswith("MemTotal"))),
    "page_size": os.sysconf("SC_PAGE_SIZE"),
    "rustc": sh("rustc", "--version"), "cargo": sh("cargo", "--version"),
    "oracle_commit": "b87d179c01ef8eae92a8ae93e4ca8b3df924dd71",
    "provari_version": sh(provari, "--version"),
    "provari_sha256": sha(provari),
    "tablebase_manifest_sha256": sha(tb),
    "tablebase_files": len(list(tb.parent.glob("*.atbw"))),
    "release_binary_sha256": sha(sys.argv[2]),
    "pgo": {"profile": "pgo/aarch64.profdata",
            "profdata_sha256": sha("pgo/aarch64.profdata"),
            "provenance_sha256": sha("pgo/aarch64.json")},
    "pmu_instructions_u": "unsupported (no PMU in this VM)",
    "pins": {"single_thread": "taskset -c 4 (Firestorm; cpu 0-3 are Icestorm here)",
             "defaults": "--threads 8, taskset -c 0-7"},
    "host_note": "same host as speed plans 2-3; CPU 4 is a Firestorm core.",
}
Path(sys.argv[1]).write_text(json.dumps(env, indent=2) + "\n")
print(json.dumps(env, indent=2))
PY
    ;;
  preflight)
    # Step 0: make test-full (log kept out of the repo), make release, tree.
    make test-full > /tmp/plan4-testfull.log 2>&1; echo "test-full rc=$?"
    make release 2> "$M/builds/release.stderr"; echo "release rc=$?"
    python3 - "$M" "$NEW" <<'PY'
import hashlib, json, re, sys
from pathlib import Path
m, binary = Path(sys.argv[1]), Path(sys.argv[2])
err = (m / "builds/release.stderr").read_text()
out = {"binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
       "expected_sha256": "f803b6aa76ef9e44aa88739973d52d76147450ae9365acf1e1ae98bf98c2d8a2",
       "mismatch_warnings": len(re.findall(r"(?im)^warning:.*(profdata|profile|hash mismatch)", err)),
       "profile": "pgo/aarch64.profdata",
       "profile_sha256": hashlib.sha256(Path("pgo/aarch64.profdata").read_bytes()).hexdigest()}
(m / "builds/release.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps(out, indent=2))
sys.exit(0 if out["binary_sha256"] == out["expected_sha256"] and out["mismatch_warnings"] == 0 else 1)
PY
    echo "rc=$?"
    python3 bench/identity.py --bin "$NEW" --expect bench/golden/tree-v2.json \
      --cpu 4 --out "$M/identity/tree-v2-cpu4.json"; echo "rc=$?"
    ;;
  train)
    # Step 1, design 2: train once into a temp dir; pgo/ untouched.
    PGO_DIR=$PGO scripts/pgo_train.sh aarch64 HEAD; echo "rc=$?"
    cp "$PGO/aarch64.json" "$M/builds/trained-profile.json"
    cp "$PGO/aarch64.profdata" "$M/builds/trained-profile.profdata"
    cp /tmp/470M1-bins/pgo-gen-aarch64/build.json "$M/builds/pgo-gen.json"
    ;;
  builds)
    # Step 1, design 3: both sides in one session, same export.
    PGO_USE=pgo/aarch64.profdata scripts/build_bin.sh plan4-base HEAD; echo "base rc=$?"
    cp /tmp/470M1-bins/plan4-base/build.json "$M/builds/base.json"
    PGO_USE=$PGO/aarch64.profdata scripts/build_bin.sh plan4-cand HEAD; echo "cand rc=$?"
    cp /tmp/470M1-bins/plan4-cand/build.json "$M/builds/cand.json"
    ;;
  aa)
    # Gate 4: the baseline against itself, per band; the short band resized once.
    python3 bench/ab.py --side base "$BASE" --side aa "$BASE" \
      --cells $LONG --repeats 20 --cpu 4 --out "$M/aa/long.json"; echo "rc=$?"
    python3 bench/ab.py --side base "$BASE" --side aa "$BASE" \
      --cells $SHORT --repeats 5 --cpu 4 --out "$M/aa/short.json"; echo "rc=$?"
    python3 bench/ab.py --side base "$BASE" --side aa "$BASE" \
      --cells $SHORT --repeats 20 --cpu 4 --out "$M/aa/short-resized.json"; echo "rc=$?"
    ;;
  ab)
    # Gate 5: baseline vs candidate, long 20 repeats, short 5.
    python3 bench/ab.py --side base "$BASE" --side cand "$CAND" \
      --cells $LONG --repeats 20 --cpu 4 --out "$M/ab/long.json"; echo "rc=$?"
    python3 bench/ab.py --side base "$BASE" --side cand "$CAND" \
      --cells $SHORT --repeats 5 --cpu 4 --out "$M/ab/short.json"; echo "rc=$?"
    ;;
  guard)
    # Gate 5's hand pair and the vs-provari diagnostic (5 repeats), then the
    # bookable 3-repeat guard row on the adopted binary.
    python3 bench/ab.py --side base "$BASE" --side cand "$CAND" \
      --side-args base "--guide hand" --side-args cand "--guide hand" \
      --cells $GUARD --repeats 5 --cpu 4 --out "$M/guard/cand-vs-base.json"; echo "rc=$?"
    python3 bench/ab.py --side ref "$PROVARI" --side cand "$CAND" \
      --side-args ref "--guide hand" --side-args cand "--guide hand" \
      --cells $GUARD --repeats 5 --cpu 4 --out "$M/guard/cand-vs-provari.json"; echo "rc=$?"
    python3 bench/run_bench.py --mode row --set bench/sets/guard.json \
      --guide hand --threads 1 --candidate-guide hand --candidate-bundled \
      --candidate-threads 1 --bin "$NEW" --cpu 4 --claim --out "$M/guard/row"; echo "rc=$?"
    ;;
  proofs)
    # Gate 1/2: .pvr bytes and both checkers on the 16 A/B and 3 guard cells.
    python3 "$M/proofs.py"; echo "rc=$?"
    ;;
  identity)
    # Gate 1: tree-v2 on the adopted binary.
    python3 bench/identity.py --bin "$NEW" --expect bench/golden/tree-v2.json \
      --cpu 4 --out "$M/identity/tree-v2-cand-cpu4.json"; echo "rc=$?"
    ;;
  rows)
    # Gate 5's defaults clause (best-v1 strong, old vs new) and gate 7's rows.
    python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
      --guide model --threads 1 --tablebases "$TB" --repeats 5 --side cand \
      --baseline-bin "$BASE" --bin "$CAND" --candidate-defaults \
      --candidate-bundled --claim --cpu 0-7 --out "$M/threaded"; echo "rc=$?"
    for side in old new; do
      bin=$BASE; [ $side = new ] && bin=$NEW
      python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
        --guide model --threads 1 --tablebases "$TB" --repeats 3 --bin "$bin" \
        --candidate-defaults --candidate-bundled --candidate-threads 1 \
        --claim --cpu 4 --out "$M/goal-strong-$side"; echo "goal $side rc=$?"
      python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
        --guide model --threads 1 --tablebases "$TB" --repeats 5 --bin "$bin" \
        --candidate-defaults --candidate-bundled --claim --cpu 0-7 \
        --out "$M/best-strong-$side"; echo "best $side rc=$?"
    done
    python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
      --split held-out --guide model --threads 1 --tablebases "$TB" \
      --repeats 3 --bin "$NEW" --candidate-defaults --candidate-bundled \
      --candidate-threads 1 --claim --cpu 4 --out "$M/goal-held-out-new"; echo "rc=$?"
    ;;
  adopt)
    # Step 3, design 6: copy the measured pair; make release must reproduce it.
    cp pgo/aarch64.profdata "$M/builds/old-committed.profdata"
    cp pgo/aarch64.json "$M/builds/old-committed.json"
    cp "$PGO/aarch64.profdata" pgo/aarch64.profdata
    cp "$PGO/aarch64.json" pgo/aarch64.json
    make release 2> "$M/builds/release-adopted.stderr"; echo "release rc=$?"
    python3 - "$M" <<'PY'
import hashlib, json, re, sys
from pathlib import Path
m = Path(sys.argv[1])
err = (m / "builds/release-adopted.stderr").read_text()
out = {"binary_sha256": hashlib.sha256(Path("target/release/470MI").read_bytes()).hexdigest(),
       "mismatch_warnings": len(re.findall(r"(?im)^warning:.*(profdata|profile|hash mismatch)", err)),
       "profile": "pgo/aarch64.profdata",
       "profile_sha256": hashlib.sha256(Path("pgo/aarch64.profdata").read_bytes()).hexdigest()}
(m / "builds/release-adopted.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps(out, indent=2))
PY
    ;;
  gates)
    python3 "$M/gates.py" "$M"; echo "rc=$?"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
