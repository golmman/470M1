#!/bin/sh
# The commands run for guided plan 22's evidence (record, not a test).
# Repo /workspace/470M1 at HEAD 4f828e0; BINS=/tmp/470M1-bins; ORACLE=/tmp/470M1-oracle.

# Step 1: setup.
make oracle tablebases
scripts/build_bin.sh base HEAD            # sha256 0a0969a7…d2318d
make test && make test-full

# Step 2: source diff (read-only).
git -C $ORACLE/provari rev-parse HEAD      # b87d179c01ef8eae92a8ae93e4ca8b3df924dd71
# Compare dfpn/{numbers,expand,mid,guide,model_guide,grade,record,mates,simulate,replay}.rs
# with $ORACLE/provari/src/dfpn.rs, src/dfpn/atomic.rs and src/board.rs.

# Step 3: the probe binary and the divergence roots.
#   git apply docs/plans/guided/measurements/plan22/probe.patch
#   scripts/build_bin.sh base-probe worktree      # sha256 in build.json
#   git checkout -- crates/atomic-470m1/src/dfpn/mid.rs src/app/commands/prove.rs
# The reference side is a local copy of $ORACLE/provari with the same DUMP_ROOT
# print in src/dfpn.rs's mid and the child print in src/dfpn/atomic.rs.
BIN=/tmp/470M1-bins/base-probe/470MI
for fen in \
  "r1b1kbnr/pp1p2pp/2pPn3/q4pN1/2B1p3/2P1P3/PP3PPP/RNBQK2R w KQkq - 1 5" \
  "rnbq1bnr/pp1P1k1p/2p2Bp1/5p2/4p3/8/PPP1PPPP/RN1QKB1R w KQ - 5 6" \
  "rnb1kb1r/pppp2pp/7n/4pp2/3PP3/8/PPP2PPP/RNBQKB1R w KQkq - 1 3" \
  "rnbq1bkr/pp1P3p/2p1ppp1/8/3QP1P1/2N5/PPP2P1P/R3KB1R w KQ - 2 5"; do
  DUMP_ROOT=1 $BIN prove "$fen" --seconds 5 --memory 192 --json
done

# Step 3: the first search divergence (DUMP_TREE in the same probe, and in the
# reference copy), on the four cell roots, base against the reference.

# Step 4: the shorter-proof ceiling, base probe, 60 s cap.
for c in 61e7 8896 c2bf dfc0; do
  fen=$(python3 -c "import json;s=json.load(open('bench/sets/goal-v1.json'));print([x['fen'] for x in s['cells'] if x['id'].startswith('$c')][0])")
  echo "===== $c"
  SHORTEN=1 $BIN prove "$fen" --seconds 60 --memory 192 --json 2>&1 >/dev/null | grep '^shorten'
done > shorten-ceiling.txt

# Step 5: the lever.
#   git apply docs/plans/guided/measurements/plan22/lever.patch
#   scripts/build_bin.sh lever worktree           # sha256 0ed2debd…21cbbbe
#   git checkout -- crates/atomic-470m1/src/dfpn/{guide,expand,mid,model_guide}.rs
#   rm crates/atomic-470m1/src/dfpn/model_guide/order.rs
LEVER=/tmp/470M1-bins/lever/470MI
python3 bench/identity.py --bin /tmp/470M1-bins/base/470MI --repeat core 18985 --guide hand --cpu 1 --out /tmp/id-base-hand.json
python3 bench/identity.py --bin $LEVER --repeat core 18985 --guide hand --cpu 1 --out /tmp/id-lever-hand.json

# Step 6/7: the keep-rule A/B and the four cells.
python3 bench/ab.py --side base /tmp/470M1-bins/base/470MI --side lever $LEVER \
  --cells bench/sets/goal-v1.json:strong --repeats 5 --cpu 1 --out ab-strong.json

# Step 6: claims (base binary).
for c in 61e7a0c5244b 889610a7f3d7 c2bf494a61e0 dfc0cc9f9cf8; do
  fen=$(python3 -c "import json;s=json.load(open('bench/sets/goal-v1.json'));print([x['fen'] for x in s['cells'] if x['id']=='$c'][0])")
  /tmp/470M1-bins/base/470MI prove "$fen" --seconds 10 --memory 192 --json --proofs /tmp/plan22-proofs/$c.pvr
  /tmp/470M1-bins/base/470MI check /tmp/plan22-proofs/$c.pvr
  $ORACLE/provari/target/release/provari check /tmp/plan22-proofs/$c.pvr
done
