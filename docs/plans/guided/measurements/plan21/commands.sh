#!/bin/sh
# The commands run for guided plan 21's evidence (record, not a test).
# Repo /workspace/470M1 at HEAD cb262ad; BIN=/tmp/470M1-bins/head/470MI.

# env.json: PD19 probe fields gathered by hand (see env.json).

# Step 2: two builds
BINS=/tmp/470M1-bins   scripts/build_bin.sh head HEAD
BINS=/tmp/470M1-bins-b scripts/build_bin.sh head HEAD
# build.json assembled: a, b build.jsons + identical + equals_plan20_mapped.

# Step 3: allocation A/B (plan20 gate 6 shape; mem1 first so delta = 192 - 1)
python3 bench/ab.py --side mem1 /tmp/470M1-bins/head/470MI \
  --side mem192 /tmp/470M1-bins/head/470MI \
  --side-args mem192 "--memory 192" --side-args mem1 "--memory 1" \
  --cells e026 4445 --repeats 10 --cpu 1 \
  --out docs/plans/guided/measurements/plan21/ab-alloc.json \
  -- --seconds 10 --evals 1 --json

# Step 3: A/A diagnostic on plan19's seven short cells
python3 bench/ab.py --side a /tmp/470M1-bins/head/470MI \
  --side b /tmp/470M1-bins/head/470MI \
  --cells 4445f150cfad 4610032faa96 ae8763570b09 1eb80b92f92c \
          9a8566095b1f c5809c3fdba1 e026f93c8241 \
  --repeats 10 --cpu 1 \
  --out docs/plans/guided/measurements/plan21/aa-short.json

# Step 4: golden copied from plan20 gate4.json got values (see
# test_tools.py test_golden_matches_plan20_gate4); then:
python3 bench/identity.py --bin /tmp/470M1-bins/head/470MI \
  --expect bench/golden/tree-v1.json --cpu 1 \
  --out docs/plans/guided/measurements/plan21/identity-expect.json
python3 bench/identity.py --bin /tmp/470M1-bins/head/470MI \
  --repeat core 18985 --cpu 1 \
  --out docs/plans/guided/measurements/plan21/identity-repeat-model.json
python3 bench/identity.py --bin /tmp/470M1-bins/head/470MI \
  --repeat core 18985 --guide hand --cpu 1 \
  --out docs/plans/guided/measurements/plan21/identity-repeat-hand.json

# Step 5
python3 bench/census.py docs/plans/guided/measurements/plan19/goal-strong \
  --bin /tmp/470M1-bins/head/470MI \
  --out docs/plans/guided/measurements/plan21/census-plan19.json
# census-plan19-compare.json: field-wise diff vs plan19/census.json (max 0.0)
python3 bench/census.py docs/plans/guided/measurements/plan20/goal-strong \
  --bin /tmp/470M1-bins/head/470MI \
  --out docs/plans/guided/measurements/plan21/census.json

# Step 6: divergence on every longer cell of plan20's row
for c in 61e7 8896 c2bf dfc0; do
  python3 bench/divergence.py \
    docs/plans/guided/measurements/plan20/goal-strong $c \
    --bin /tmp/470M1-bins/head/470MI \
    --out docs/plans/guided/measurements/plan21/divergence-$c.json
done
