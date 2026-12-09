#!/usr/bin/env bash
# tune plan 1, gate 5: five base (cell, seed) pairs rerun alone on CPU 1.
set -euo pipefail
M=docs/plans/tune/measurements/plan1
for pair in 1051b3d28a27:1 1afa6ba696a7:2 dd3f89766a40:3 9da3ab788e86:1 as-m20_white:2; do
  cell=${pair%:*}; seed=${pair#*:}
  fen=$(python3 -c "import json,sys; d=[c for f in sys.argv[1:] for c in json.load(open(f))['cells']]; print([c['fen'] for c in d if c['id']=='$cell'][0])" $M/cells/S.json $M/cells/U.json)
  python3 bench/sweep.py --bin /tmp/470M1-bins/tune/470MI --cells "$cell=$fen" --seeds "$seed" \
    --cpus 1 --budget-max 280000000 --out $M/gates/alone/$cell-$seed -- --seconds 40 --memory 192 --json --threads 1
done
