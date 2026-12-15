#!/usr/bin/env bash
# speed plan7 readings on host 59e85b8531f6, in plan order, one process at a
# time. Single-thread runs pin CPU 4 (Firestorm); defaults rows pin 0-7.
# Usage: readings.sh STEP...
#   steps: rebase probe profile aa ab adopt rows gates
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/speed/measurements/plan7
BASE=/tmp/470M1-bins/plan7-base/470MI
CAND=/tmp/470M1-bins/plan7-cand-wt/470MI
NEW=target/release/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
LONG="1051b3d28a27 18985b7b1ff9 1afa6ba696a7 61e7a0c5244b 69b38a99ef0a 889610a7f3d7 8ac94bdaadd9 b9a7ed7eb368 c2bf494a61e0 db6a741c723f dd3f89766a40 dfc0cc9f9cf8"
SHORT="4445f150cfad 4610032faa96 ae8763570b09 c5809c3fdba1"
GUARD="core 1eb80b92f92c db6a741c723f"
PROBE_CELLS="dfc0cc9f9cf8 1051b3d28a27 db6a741c723f"
mkdir -p "$M"/{builds,identity,aa,ab,guard,threaded,probe/profile,rows,rebased}

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  rebase)
    for side in old; do
      python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
        --guide model --threads 1 --tablebases "$TB" --repeats 3 --bin "$BASE" \
        --candidate-defaults --candidate-bundled --candidate-threads 1 \
        --claim --cpu 4 --out "$M/rebased/goal-strong-$side"
      python3 bench/run_bench.py --mode row --set bench/sets/guard.json \
        --guide hand --threads 1 --candidate-guide hand --candidate-bundled \
        --candidate-threads 1 --bin "$BASE" --cpu 4 --claim --out "$M/rebased/guard-$side"
      python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
        --guide model --threads 1 --tablebases "$TB" --repeats 5 --bin "$BASE" \
        --candidate-defaults --candidate-bundled --claim --cpu 0-7 \
        --out "$M/rebased/best-strong-$side"
    done
    ;;
  probe)
    PGO_USE=pgo/aarch64.profdata CARGO_PROFILE_RELEASE_DEBUG=2 \
      scripts/build_bin.sh plan7-probe HEAD "$M/probe/probe.patch" \
      > /tmp/plan7-probe-build.log 2>&1; echo "probe build rc=$?"
    cp /tmp/470M1-bins/plan7-probe/build.json "$M/probe/build.json"
    # Profile-guided probe binary reproduces release counters on the three
    # cells; its expansion sequence is dumped under /tmp for simulation.
    mkdir -p /tmp/plan7-probe-seq
    for cid in $PROBE_CELLS; do
      fen=$(python3 -c "import sys; sys.path.insert(0, 'bench'); import runs; print(runs.cells('$cid')[0]['fen'])")
      PLAN7_PROBE_OUT="/tmp/plan7-probe-seq/$cid.bin" \
        taskset -c 4 /tmp/470M1-bins/plan7-probe/470MI prove "$fen" \
        --seconds 10 --memory 192 --json --threads 1 \
        > "$M/probe/$cid.release.json" 2> "$M/probe/$cid.stderr"
      taskset -c 4 "$BASE" prove "$fen" --seconds 10 --memory 192 --json \
        --threads 1 > "$M/probe/$cid.base.json" 2>/dev/null
    done
    python3 "$M/probe/probe.py" --dir /tmp/plan7-probe-seq \
      --out "$M/probe/census.json" > "$M/probe/census.txt" 2>&1
    ;;
  profile)
    RUSTFLAGS="-Cprofile-use=$(pwd)/pgo/aarch64.profdata" \
      CARGO_PROFILE_RELEASE_DEBUG=2 \
      cargo build --release --features bundled-data --target-dir /tmp/470M1-plan7-prof \
      > /tmp/plan7-prof-build.log 2>&1; echo "prof build rc=$?"
    ;;
  aa)
    python3 bench/ab.py --side base "$BASE" --side aa "$BASE" \
      --cells $LONG --repeats 20 --cpu 4 --out "$M/aa/long.json"
    python3 bench/ab.py --side base "$BASE" --side aa "$BASE" \
      --cells $SHORT --repeats 5 --cpu 4 --out "$M/aa/short.json"
    ;;
  ab)
    python3 bench/ab.py --side base "$BASE" --side cand "$CAND" \
      --cells $LONG --repeats 20 --cpu 4 --out "$M/ab/long.json"
    python3 bench/ab.py --side base "$BASE" --side cand "$CAND" \
      --cells $SHORT --repeats 5 --cpu 4 --out "$M/ab/short.json"
    python3 bench/ab.py --side base "$BASE" --side cand "$CAND" \
      --side-args base "--guide hand" --side-args cand "--guide hand" \
      --cells $GUARD --repeats 5 --cpu 4 --out "$M/guard/cand-vs-base.json"
    python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
      --guide model --threads 1 --tablebases "$TB" --repeats 5 --side cand \
      --baseline-bin "$BASE" --bin "$CAND" --candidate-defaults \
      --candidate-bundled --claim --cpu 0-7 --out "$M/threaded"
    ;;
  adopt)
    cp pgo/aarch64.json "$M/builds/old-committed.json"
    cp pgo/aarch64.profdata "$M/builds/old-committed.profdata"
    cp /tmp/470M1-plan7-pgo/aarch64.profdata pgo/aarch64.profdata
    cp /tmp/470M1-plan7-pgo/aarch64.json pgo/aarch64.json
    make release 2> /tmp/plan7-release-adopted.stderr; echo "release rc=$?"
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
  gates)
    python3 "$M/gates.py"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
