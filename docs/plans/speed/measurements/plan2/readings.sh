#!/usr/bin/env bash
# speed plan2 readings on host 0aa5dec9aa8f, in plan order, one process at a
# time. Single-thread rows pin CPU 4 (Firestorm; 0-3 are Icestorm here) and
# the default-thread row pins 0-7; the driver records `cpu` on every run.
# Usage: readings.sh STEP...
#   steps: preflight rows guard-check profile calls gates
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/speed/measurements/plan2
BIN=target/release/470MI
CALLS=/tmp/470M1-bins/calls/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
WANT=f803b6aa76ef9e44aa88739973d52d76147450ae9365acf1e1ae98bf98c2d8a2
mkdir -p "$M/builds" "$M/identity" "$M/profile" "$M/calls"

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  preflight)
    # Step 0: the product build, the tree, the oracle and the tablebases.
    make release 2> "$M/builds/release.stderr"; echo "release rc=$?"
    python3 - "$M" "$BIN" "$PROVARI" "$TB" "$WANT" <<'PY'
import hashlib, json, re, subprocess, sys
from pathlib import Path
m, binary, provari, tb, want = Path(sys.argv[1]), *sys.argv[2:6]
h = lambda p: hashlib.sha256(Path(p).read_bytes()).hexdigest()
err = (m / "builds/release.stderr").read_text()
manifest = Path(tb) / "3-4-5.atbw.md5"
release = {
    "binary_sha256": h(binary), "expected_sha256": want,
    "same_binary": h(binary) == want,
    "mismatch_warnings": len(re.findall(r"(?im)^warning:.*(profdata|profile|hash mismatch)", err)),
    "plain_notice": "building without a profile" in err,
    "profile": "pgo/aarch64.profdata",
    "profile_sha256": h("pgo/aarch64.profdata"),
}
(m / "builds/release.json").write_text(json.dumps(release, indent=2) + "\n")
version = subprocess.run([provari, "--version"], capture_output=True, text=True).stdout.strip()
oracle = {
    "provari_version": version, "provari_sha256": h(provari),
    "oracle_commit": "b87d179c01ef8eae92a8ae93e4ca8b3df924dd71",
    "tablebase_manifest": str(manifest),
    "tablebase_manifest_sha256": h(manifest),
    "tablebase_files": len(list(Path(tb).glob("*.atbw"))),
}
(m / "builds/oracle.json").write_text(json.dumps(oracle, indent=2) + "\n")
print(json.dumps({"release": release, "oracle": oracle}, indent=2))
sys.exit(0 if release["same_binary"] and release["mismatch_warnings"] == 0
         and not release["plain_notice"] else 1)
PY
    echo "rc=$?"
    python3 bench/identity.py --bin "$BIN" --expect bench/golden/tree-v2.json \
      --cpu 4 --out "$M/identity/tree-v2-cpu4.json"; echo "rc=$?"
    ;;
  rows)
    # Step 1: the three lines re-read on this host, at the CPU-4 pin.
    python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
      --guide model --threads 1 --tablebases "$TB" --repeats 3 --bin "$BIN" \
      --candidate-defaults --candidate-bundled --candidate-threads 1 \
      --cpu 4 --claim --out "$M/goal-strong"; echo "rc=$?"
    python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
      --split held-out --guide model --threads 1 --tablebases "$TB" \
      --repeats 3 --bin "$BIN" --candidate-defaults --candidate-bundled \
      --candidate-threads 1 --cpu 4 --claim --out "$M/goal-held-out"; echo "rc=$?"
    python3 bench/run_bench.py --mode row --set bench/sets/guard.json \
      --guide hand --threads 1 --candidate-guide hand --candidate-bundled \
      --candidate-threads 1 --bin "$BIN" --cpu 4 --claim \
      --out "$M/guard"; echo "rc=$?"
    python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
      --guide model --threads 1 --tablebases "$TB" --repeats 5 --bin "$BIN" \
      --candidate-defaults --candidate-bundled --cpu 0-7 --claim \
      --out "$M/best-strong"; echo "rc=$?"
    python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
      --split held-out --guide model --threads 1 --tablebases "$TB" \
      --repeats 5 --bin "$BIN" --candidate-defaults --candidate-bundled \
      --cpu 0-7 --claim --out "$M/best-held-out"; echo "rc=$?"
    ;;
  profile)
    # Step 2: where the long cells' time goes, both sides, same cells.
    python3 bench/profile.py record \
      --side ref "$PROVARI" provari --side cand "$BIN" ours \
      --side-args ref "--guide model --seed 0 --tablebases $TB" \
      --cells dfc0cc9f9cf8 1051b3d28a27 --repeats 5 --cpu 4 \
      --raw /tmp/470M1-plan2-profile --out "$M/profile/record.json"; echo "rc=$?"
    python3 bench/profile.py record \
      --side ref "$PROVARI" provari --side cand "$BIN" ours \
      --side-args ref "--guide model --seed 0 --tablebases $TB" \
      --cells e026f93c8241 --repeats 10 --cpu 4 \
      --raw /tmp/470M1-plan2-profile --out "$M/profile/fixed.json"; echo "rc=$?"
    python3 bench/profile.py report --profile "$M/profile/record.json" \
      --fixed "$M/profile/fixed.json" --row "$M/goal-strong" \
      --fixed-cell e026f93c8241 --out "$M/profile/report.json"; echo "rc=$?"
    ;;
  guard-check)
    # The guard row's 5-repeat diagnostic on the same pin; no row.
    python3 bench/ab.py --side ref "$PROVARI" --side cand "$BIN" \
      --side-args ref "--guide hand" --side-args cand "--guide hand" \
      --cells 1eb80b92f92c core db6a741c723f --repeats 5 --cpu 4 \
      --out "$M/guard-check.json"; echo "rc=$?"
    ;;
  calls)
    # Step 2's counter: calls per node and rows per call, a scratch build.
    PGO_USE=pgo/aarch64.profdata scripts/build_bin.sh calls worktree \
      "$M/calls/calls.patch" >/dev/null && cp /tmp/470M1-bins/calls/build.json \
      "$M/calls/build.json"; echo "rc=$?"
    python3 bench/ab.py --side release "$BIN" --side calls "$CALLS" \
      --cells dfc0cc9f9cf8 1051b3d28a27 --repeats 3 --cpu 4 \
      --out "$M/calls/ab.json"; echo "rc=$?"
    python3 - "$M" "$BIN" "$CALLS" <<'PY'
import json, subprocess, sys
from pathlib import Path
m, release, calls = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
sys.path.insert(0, "bench")
import runs
spec = {name: runs.cells(name)[0]["fen"]
        for name in ("dfc0cc9f9cf8", "1051b3d28a27")}
out = {"cells": {}}
for cid, fen in spec.items():
    rec = {}
    for side, binary in (("release", release), ("calls", calls)):
        done = subprocess.run(["taskset", "-c", "4", binary, "prove", fen,
                               "--seconds", "10", "--memory", "192", "--json",
                               "--threads", "1"], capture_output=True, text=True)
        row = json.loads(done.stdout.strip().splitlines()[-1])
        rec[side] = {k: row.get(k) for k in ("found", "mate", "nodes",
                                             "child_evals", "expansions")}
        if side == "calls":
            c, r = row.get("change_rows_calls"), row.get("change_rows_rows")
            rec[side]["calls"] = c
            rec[side]["rows"] = r
            rec[side]["calls_per_node"] = c / row["nodes"] if c else None
            rec[side]["rows_per_call"] = r / c if c else None
    rec["counters_identical"] = all(rec["release"][k] == rec["calls"][k]
                                    for k in ("found", "mate", "nodes",
                                              "child_evals", "expansions"))
    out["cells"][cid] = rec
(m / "calls/counts.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps(out, indent=2))
sys.exit(0 if all(c["counters_identical"] for c in out["cells"].values()) else 1)
PY
    echo "rc=$?"
    ;;
  gates)
    python3 "$M/gates.py" "$M"; echo "rc=$?"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
