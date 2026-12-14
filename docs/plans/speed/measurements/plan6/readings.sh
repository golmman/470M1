#!/usr/bin/env bash
# speed plan6 readings on host 0aa5dec9aa8f, in plan order, one process at a
# time. Single-thread runs pin CPU 4 (Firestorm; 0-3 are Icestorm here);
# defaults rows pin 0-7.
# Usage: readings.sh STEP...
#   steps: env preflight pin profile builds aa ab census adopt rows gates
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/speed/measurements/plan6
BASE=/tmp/470M1-bins/plan6-base/470MI
CAND=/tmp/470M1-bins/plan6-cand-wt/470MI
NEW=target/release/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
PIN=/tmp/470M1-plan6-pin
PGO=/tmp/470M1-plan6-pgo
LONG="1051b3d28a27 18985b7b1ff9 1afa6ba696a7 61e7a0c5244b 69b38a99ef0a 889610a7f3d7 8ac94bdaadd9 b9a7ed7eb368 c2bf494a61e0 db6a741c723f dd3f89766a40 dfc0cc9f9cf8"
SHORT="4445f150cfad 4610032faa96 ae8763570b09 c5809c3fdba1"
GUARD="core 1eb80b92f92c db6a741c723f"
mkdir -p "$M"/{builds,identity,aa,ab,guard,threaded,census,rows}

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    python3 - "$M/env.json" "$NEW" "$PROVARI" <<'PY'
import hashlib, json, os, platform, subprocess, sys
from pathlib import Path
def sh(*a): return subprocess.run(a, capture_output=True, text=True).stdout.strip()
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
provari=sys.argv[3]; tb=Path('/tmp/470M1-oracle/tablebases/3-4-5/3-4-5.atbw.md5')
cg=Path('/sys/fs/cgroup/cpu.max')
env={'date':sh('date','-u','-Iseconds'),'host':platform.node(),
 'platform':platform.platform(),'machine':platform.machine(),
 'cpus_online':os.cpu_count(),'affinity':sorted(os.sched_getaffinity(0)),
 'nproc':int(sh('nproc')),
 'cpu_map':{'0':'Icestorm','1':'Icestorm','2':'Icestorm','3':'Icestorm',
            '4':'Firestorm','5':'Firestorm','6':'Firestorm','7':'Firestorm'},
 'cgroup_cpu_max':cg.read_text().strip() if cg.exists() else None,
 'mem_total_kb':int(next(l.split()[1] for l in open('/proc/meminfo')
                        if l.startswith('MemTotal'))),
 'page_size':os.sysconf('SC_PAGE_SIZE'),'rustc':sh('rustc','--version'),
 'cargo':sh('cargo','--version'),
 'oracle_commit':'b87d179c01ef8eae92a8ae93e4ca8b3df924dd71',
 'provari_version':sh(provari,'--version'),'provari_sha256':sha(provari),
 'tablebase_manifest_sha256':sha(tb),
 'tablebase_files':len(list(tb.parent.glob('*.atbw'))),
 'release_binary_sha256':sha(sys.argv[2]),
 'pgo':{'profile':'pgo/aarch64.profdata',
        'profdata_sha256':sha('pgo/aarch64.profdata'),
        'provenance_sha256':sha('pgo/aarch64.json')},
 'pmu_instructions_u':'unsupported (no PMU in this VM)',
 'pins':{'single_thread':'taskset -c 4 (Firestorm; cpu 0-3 are Icestorm here)',
         'defaults':'--threads 8, taskset -c 0-7'},
 'host_note':'same host as speed plans 2-5; CPU 4 is a Firestorm core.'}
Path(sys.argv[1]).write_text(json.dumps(env,indent=2)+'\n')
print(json.dumps(env,indent=2))
PY
    ;;
  preflight)
    make test-full > /tmp/plan6-testfull.log 2>&1; echo "test-full rc=$?"
    cargo test --release --test differential rules_differential_full \
      -- --ignored --nocapture > /tmp/plan6-differential.log 2>&1
    echo "differential rc=$?"
    make release 2> "$M/builds/release-preflight.stderr"; echo "release rc=$?"
    sha256sum target/release/470MI
    python3 bench/identity.py --bin "$NEW" --expect bench/golden/tree-v2.json \
      --cpu 4 --out "$M/identity/tree-v2-release-cpu4.json"; echo "identity rc=$?"
    ;;
  pin)
    # Agents do not commit; the scratch clone carries the pin so the profile
    # trains a clean tree. The product worktree holds the same six files.
    rm -rf "$PIN"
    git clone -q --no-hardlinks . "$PIN"
    ( cd "$PIN" && for f in Cargo.toml Cargo.lock PROVENANCE.md \
        scripts/unsafe_feature_gate.sh crates/atomic-470m1/Cargo.toml \
        docs/plans/movegen/wishlist4.md; do cp "$OLDPWD/$f" "$f"; done
      mkdir -p data && cp "$OLDPWD"/data/{network.nnue,model.json} data/
      git add -A
      git -c user.name="470MI execution" -c user.email="execution@localhost" \
        commit -q -m "pin atomic-movegen 2.11.1 (W11)" )
    ( cd "$PIN" && git rev-parse HEAD && git status --porcelain )
    ;;
  profile)
    ( cd "$PIN" && PGO_DIR="$PGO" scripts/pgo_train.sh aarch64 HEAD ) \
      > /tmp/plan6-pgo-train.log 2>&1; echo "train rc=$?"
    cp "$PGO/aarch64.json" "$M/builds/trained-profile.json"
    ;;
  builds)
    PGO_USE=pgo/aarch64.profdata scripts/build_bin.sh plan6-base 14fcd93 \
      > /tmp/plan6-base-build.log 2>&1; echo "base rc=$?"
    cp /tmp/470M1-bins/plan6-base/build.json "$M/builds/base.json"
    ( cd "$PIN" && PGO_USE="$PGO/aarch64.profdata" \
        scripts/build_bin.sh plan6-cand HEAD ) \
      > /tmp/plan6-cand-build.log 2>&1; echo "cand-scratch rc=$?"
    cp /tmp/470M1-bins/plan6-cand/build.json "$M/builds/cand-scratch.json"
    PGO_USE="$PGO/aarch64.profdata" scripts/build_bin.sh plan6-cand-wt worktree \
      > /tmp/plan6-cand-wt-build.log 2>&1; echo "cand-wt rc=$?"
    cp /tmp/470M1-bins/plan6-cand-wt/build.json "$M/builds/cand.json"
    for side in base cand; do
      python3 bench/identity.py --bin "/tmp/470M1-bins/plan6-${side}/470MI" \
        --expect bench/golden/tree-v2.json --cpu 4 \
        --out "$M/identity/tree-v2-${side}-cpu4.json"; echo "identity $side rc=$?"
    done
    ;;
  aa)
    python3 bench/ab.py --side base "$BASE" --side aa "$BASE" \
      --cells $LONG --repeats 20 --cpu 4 --out "$M/aa/long.json"
    python3 bench/ab.py --side base "$BASE" --side aa "$BASE" \
      --cells $SHORT --repeats 5 --cpu 4 --out "$M/aa/short.json"
    python3 bench/ab.py --side base "$BASE" --side aa "$BASE" \
      --cells $SHORT --repeats 20 --cpu 4 --out "$M/aa/short-resized.json"
    ;;
  ab)
    python3 bench/ab.py --side base "$BASE" --side cand "$CAND" \
      --cells $LONG --repeats 20 --cpu 4 --out "$M/ab/long.json"
    python3 bench/ab.py --side base "$BASE" --side cand "$CAND" \
      --cells $SHORT --repeats 5 --cpu 4 --out "$M/ab/short.json"
    python3 bench/ab.py --side base "$BASE" --side cand "$CAND" \
      --side-args base "--guide hand" --side-args cand "--guide hand" \
      --cells $GUARD --repeats 5 --cpu 4 --out "$M/guard/cand-vs-base.json"
    python3 bench/ab.py --side ref "$PROVARI" --side cand "$CAND" \
      --side-args ref "--guide hand" --side-args cand "--guide hand" \
      --cells $GUARD --repeats 5 --cpu 4 --out "$M/guard/cand-vs-provari.json"
    python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
      --guide model --threads 1 --tablebases "$TB" --repeats 5 --side cand \
      --baseline-bin "$BASE" --bin "$CAND" --candidate-defaults \
      --candidate-bundled --claim --cpu 0-7 --out "$M/threaded"
    ;;
  census)
    RUSTFLAGS="-Cdebuginfo=2" CARGO_PROFILE_RELEASE_DEBUG=2 \
      scripts/build_bin.sh plan6-census-base 14fcd93 \
      > /tmp/plan6-census-base-build.log 2>&1
    ( cd "$PIN" && RUSTFLAGS="-Cdebuginfo=2" CARGO_PROFILE_RELEASE_DEBUG=2 \
        scripts/build_bin.sh plan6-census-cand HEAD ) \
      > /tmp/plan6-census-cand-build.log 2>&1
    python3 "$M/census.py" --bin /tmp/470M1-bins/plan6-census-base/470MI \
      --out "$M/census/base.json" --raw /tmp/470M1-plan6-census-base
    python3 "$M/census.py" --bin /tmp/470M1-bins/plan6-census-cand/470MI \
      --out "$M/census/cand.json" --raw /tmp/470M1-plan6-census-cand
    ;;
  adopt)
    cp pgo/aarch64.json "$M/builds/old-committed.json"
    cp "$PGO/aarch64.profdata" pgo/aarch64.profdata
    cp "$PGO/aarch64.json" pgo/aarch64.json
    make release 2> /tmp/plan6-release-adopted.stderr; echo "release rc=$?"
    sha256sum target/release/470MI
    ;;
  rows)
    for side in old new; do
      bin=$BASE; [ $side = new ] && bin=$NEW
      python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
        --guide model --threads 1 --tablebases "$TB" --repeats 3 --bin "$bin" \
        --candidate-defaults --candidate-bundled --candidate-threads 1 \
        --claim --cpu 4 --out "$M/rows/goal-strong-$side"
      python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
        --guide model --threads 1 --tablebases "$TB" --repeats 5 --bin "$bin" \
        --candidate-defaults --candidate-bundled --claim --cpu 0-7 \
        --out "$M/rows/best-strong-$side"
    done
    python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
      --split held-out --guide model --threads 1 --tablebases "$TB" \
      --repeats 3 --bin "$NEW" --candidate-defaults --candidate-bundled \
      --candidate-threads 1 --claim --cpu 4 --out "$M/rows/goal-held-out-new"
    python3 bench/run_bench.py --mode row --set bench/sets/guard.json \
      --guide hand --threads 1 --candidate-guide hand --candidate-bundled \
      --candidate-threads 1 --bin "$NEW" --cpu 4 --claim --out "$M/guard/row"
    ;;
  proofs)
    python3 "$M/proofs.py"
    ;;
  gates)
    python3 "$M/gates.py"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
