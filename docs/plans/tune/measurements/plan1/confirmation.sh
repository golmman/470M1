#!/usr/bin/env bash
# tune plan 1, step 5: confirmation (seeds 4-6) of the arms that passed selection.
set -euo pipefail
M=docs/plans/tune/measurements/plan1
python3 bench/sweep.py --bin /tmp/470M1-bins/tune/470MI \
  --cells $M/cells/S.json $M/cells/U.json --seeds 4 5 6 \
  --arm EF_B_hi TUNE_EF_B=8 --cpus 1-7 --budget-max 280000000 --budget-factor 3 \
  --out $M/confirmation -- --seconds 40 --memory 192 --json --threads 1
