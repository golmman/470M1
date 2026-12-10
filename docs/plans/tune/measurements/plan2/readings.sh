#!/usr/bin/env bash
# tune plan2 readings on the 8-core host, in plan order, one process at a time.
# speed plan1's shape: env, aa, ab, guard, threaded, rows, plus solo plan5's
# stress step. Base is pgo (today's product), candidate ef (EF_B compiled).
# Usage: readings.sh STEP...
#   steps: env aa ab guard threaded rows stress
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/tune/measurements/plan2
P2=docs/plans/solo/measurements/plan2
BINS=/tmp/470M1-bins
BASE=$BINS/pgo/470MI
EF=$BINS/ef/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
ROW=(python3 bench/run_bench.py --mode row --guide model --threads 1)
CAND=(--candidate-defaults --candidate-bundled --candidate-threads 1)
# solo plan4 design 2, unchanged: A/A base medians under 0.2 s get 20.
SHORT=(1eb80b92f92c 4445f150cfad 4610032faa96 9a8566095b1f ae8763570b09 c5809c3fdba1 e026f93c8241)
SHORT_REPEATS=${SHORT_REPEATS:-20}
# Plan design 7: long cells 5 repeats (speed used 20), the 7 short ones 20.
# Gate 5's one allowed miss resizes every cell to 20: LONG_REPEATS=20.
LONG_REPEATS=${LONG_REPEATS:-5}
PER=(--repeats "$LONG_REPEATS")
for c in "${SHORT[@]}"; do PER+=(--cell-repeats "$c=$SHORT_REPEATS"); done
# Overrun rule (plan): the threaded diagnostic may drop to 3 repeats.
THREADED_REPEATS=${THREADED_REPEATS:-5}
mkdir -p "$M"

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    # solo plan2's env step, unchanged apart from the output path and binary.
    awk '/<<.PY.$/ {f=1; next} f && /^PY$/ {exit} f' "$P2/readings.sh" \
      | python3 - "$M/env.json" "$PROVARI" "$BASE"; echo "rc=$?"
    ;;
  aa)
    # Step 5, gate 5 (host resolution): pgo vs pgo.
    taskset -c 1 "${ROW[@]}" --side cand --baseline-bin "$BASE" --bin "$BASE" \
      --set bench/sets/goal-v1.json --tablebases "$TB" "${PER[@]}" "${CAND[@]}" --claim \
      --out "$M/aa"; echo "rc=$?"
    ;;
  ab)
    # Step 6, gate 6 (keep): pgo vs ef, same shape.
    taskset -c 1 "${ROW[@]}" --side cand --baseline-bin "$BASE" --bin "$EF" \
      --set bench/sets/goal-v1.json --tablebases "$TB" "${PER[@]}" "${CAND[@]}" --claim \
      --out "$M/ab"; echo "rc=$?"
    ;;
  guard)
    # Gate 6's hand guard pair: pgo vs ef, --guide hand, one thread.
    taskset -c 1 python3 bench/run_bench.py --mode row --set bench/sets/guard.json --guide hand --threads 1 \
      --side cand --baseline-bin "$BASE" --bin "$EF" --candidate-guide hand --candidate-bundled \
      --candidate-threads 1 --repeats 20 --claim --out "$M/guard-pair"; echo "rc=$?"
    ;;
  threaded)
    # Gate 6's threaded clause: defaults (all cores), best-v1 strong, unpinned.
    "${ROW[@]}" --side cand --baseline-bin "$BASE" --bin "$EF" --set bench/sets/best-v1.json \
      --tablebases "$TB" --repeats "$THREADED_REPEATS" --candidate-defaults --candidate-bundled --claim \
      --out "$M/threaded"; echo "rc=$?"
    ;;
  rows)
    # Step 7 (only if kept): solo plan5's rows and best steps on ef.
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --tablebases "$TB" --repeats 3 --bin "$EF" \
      "${CAND[@]}" --claim --out "$M/goal-strong"; echo "rc=$?"
    taskset -c 1 "${ROW[@]}" --set bench/sets/goal-v1.json --split held-out --tablebases "$TB" --repeats 3 \
      --bin "$EF" "${CAND[@]}" --claim --out "$M/goal-held-out"; echo "rc=$?"
    taskset -c 1 python3 bench/run_bench.py --mode row --set bench/sets/guard.json --guide hand --threads 1 \
      --candidate-guide hand --candidate-bundled --candidate-threads 1 --bin "$EF" --claim \
      --out "$M/guard"; echo "rc=$?"
    "${ROW[@]}" --set bench/sets/best-v1.json --tablebases "$TB" --repeats 5 \
      --bin "$EF" --candidate-defaults --candidate-bundled --claim --out "$M/best-strong"; echo "rc=$?"
    # Gate 7: best-v1's held-out cells after strong.
    "${ROW[@]}" --set bench/sets/best-v1.json --split held-out --tablebases "$TB" --repeats 5 \
      --bin "$EF" --candidate-defaults --candidate-bundled --claim --out "$M/best-held-out"; echo "rc=$?"
    python3 bench/decompose.py "$M/goal-strong" --out "$M/decompose.json" >/dev/null; echo "rc=$?"
    ;;
  stress)
    # solo plan5's stress step on ef: the 29 best-v1 cells x 3, defaults.
    python3 bench/stress.py --bin "$EF" --cells bench/sets/best-v1.json:all --repeats 3 \
      --proofs /tmp/470M1-stress/tune2/best --out "$M/stress-best.json"; echo "rc=$?"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
