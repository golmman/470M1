#!/usr/bin/env bash
# tune plan 1, step 4: selection (seeds 1-3). Run from the repo root.
set -euo pipefail
M=docs/plans/tune/measurements/plan1
ARMS=(
  --arm THREAT_lo TUNE_THREAT=2 --arm THREAT_hi TUNE_THREAT=6
  --arm QUIET_lo TUNE_QUIET=5 --arm QUIET_hi TUNE_QUIET=14
  --arm HANGING_lo TUNE_HANGING=8 --arm HANGING_hi TUNE_HANGING=23
  --arm WEAK_THREAT_lo TUNE_WEAK_THREAT=4 --arm WEAK_THREAT_hi TUNE_WEAK_THREAT=12
  --arm EVASIONS_lo TUNE_EVASIONS=4 --arm EVASIONS_hi TUNE_EVASIONS=12
  --arm UNLIKELY_lo TUNE_UNLIKELY=1 --arm UNLIKELY_hi TUNE_UNLIKELY=3
  --arm EF_A_lo TUNE_EF_A=5 --arm EF_A_hi TUNE_EF_A=15
  --arm EF_B_lo TUNE_EF_B=3 --arm EF_B_hi TUNE_EF_B=8
  --arm MAGNITUDE_lo TUNE_MAGNITUDE=0.125 --arm MAGNITUDE_hi TUNE_MAGNITUDE=0.375
  --arm EPSILON_lo TUNE_EPSILON=4 --arm EPSILON_hi TUNE_EPSILON=12
)
python3 bench/sweep.py --bin /tmp/470M1-bins/tune/470MI \
  --cells $M/cells/S.json $M/cells/U.json --seeds ${SEEDS:-1 2 3} \
  "${ARMS[@]}" --cpus 1-7 --budget-max 280000000 --budget-factor 3 \
  --out $M/${OUT:-selection} -- --seconds 40 --memory 192 --json --threads 1
