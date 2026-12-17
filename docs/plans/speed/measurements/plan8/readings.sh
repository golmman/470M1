#!/usr/bin/env bash
# speed plan8 readings on host 2dfe37a03b4b, in plan order, one process at a
# time. Single-thread runs pin CPU 4 (Firestorm; 0-3 are Icestorm here);
# defaults rows pin 0-7.
# Usage: readings.sh STEP...
#   steps: profile builds rebased aa ab guard proofs gates
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/speed/measurements/plan8
BASE=/tmp/470M1-bins/plan8-base/470MI
CAND=/tmp/470M1-bins/plan8-cand/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
PGO=/tmp/470M1-plan8-pgo
LONG="1051b3d28a27 18985b7b1ff9 1afa6ba696a7 61e7a0c5244b 69b38a99ef0a 889610a7f3d7 8ac94bdaadd9 b9a7ed7eb368 c2bf494a61e0 db6a741c723f dd3f89766a40 dfc0cc9f9cf8"
SHORT="4445f150cfad 4610032faa96 ae8763570b09 c5809c3fdba1"
GUARD="core 1eb80b92f92c db6a741c723f"
mkdir -p "$M"/{builds,identity,aa,ab,guard,rebased,threaded,rows}

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  profile)
    rm -rf "$PGO"
    PGO_DIR="$PGO" scripts/pgo_train.sh aarch64 HEAD \
      > /tmp/plan8-pgo-train.log 2>&1; echo "train rc=$?"
    cp "$PGO/aarch64.json" "$M/builds/trained-profile.json"
    ;;
  builds)
    PGO_USE=pgo/aarch64.profdata scripts/build_bin.sh plan8-base HEAD \
      > /tmp/plan8-base-build.log 2>&1; echo "base rc=$?"
    cp /tmp/470M1-bins/plan8-base/build.json "$M/builds/base.json"
    PGO_USE="$PGO/aarch64.profdata" scripts/build_bin.sh plan8-cand HEAD \
      > /tmp/plan8-cand-build.log 2>&1; echo "cand rc=$?"
    cp /tmp/470M1-bins/plan8-cand/build.json "$M/builds/cand.json"
    for side in base cand; do
      python3 bench/identity.py --bin "/tmp/470M1-bins/plan8-${side}/470MI" \
        --expect bench/golden/tree-v2.json --cpu 4 \
        --out "$M/identity/tree-v2-${side}-cpu4.json"
    done
    ;;
  rebased)
    python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
      --guide model --threads 1 --tablebases "$TB" --repeats 3 --bin "$BASE" \
      --candidate-defaults --candidate-bundled --candidate-threads 1 \
      --claim --cpu 4 --out "$M/rebased/goal-strong-old"
    python3 bench/run_bench.py --mode row --set bench/sets/guard.json \
      --guide hand --threads 1 --candidate-guide hand --candidate-bundled \
      --candidate-threads 1 --bin "$BASE" --cpu 4 --claim \
      --out "$M/rebased/guard-old"
    python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
      --guide model --threads 1 --tablebases "$TB" --repeats 5 --bin "$BASE" \
      --candidate-defaults --candidate-bundled --claim --cpu 0-7 \
      --out "$M/rebased/best-strong-old"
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
    ;;
  guard)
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
  proofs)
    python3 "$M/proofs.py"
    ;;
  gates)
    python3 "$M/gates.py"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
