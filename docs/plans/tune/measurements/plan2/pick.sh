#!/usr/bin/env bash
# tune plan 2, step 2: value pick (seeds 7-9). Run from the repo root.
# ARMS overrides the arm list for a later seeds 10-12 run (OUT=pick2).
set -euo pipefail
M=docs/plans/tune/measurements/plan2
P1=docs/plans/tune/measurements/plan1
if [ -n "${ARMS:-}" ]; then
  read -ra ARM_ARGS <<< "$ARMS"
else
  ARM_ARGS=(
    --arm EF_B_8 TUNE_EF_B=8
    --arm EF_B_10 TUNE_EF_B=10
    --arm EF_B_12 TUNE_EF_B=12
    --arm EF_B_16 TUNE_EF_B=16
  )
fi
python3 bench/sweep.py --bin /tmp/470M1-bins/tune/470MI \
  --cells $P1/cells/S.json $P1/cells/U.json --seeds ${SEEDS:-7 8 9} \
  "${ARM_ARGS[@]}" --cpus 1-7 --budget-max 280000000 --budget-factor 3 \
  --out $M/${OUT:-pick} -- --seconds 40 --memory 192 --json --threads 1
