#!/usr/bin/env bash
# speed plan3 readings on host 0aa5dec9aa8f, in plan order, one process at a
# time. Single-thread runs pin CPU 4 (Firestorm; 0-3 are Icestorm here).
# Usage: readings.sh STEP...
#   steps: env preflight probe profile calls aa ab-v4 ab-cand ab-headpgo gates
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
M=docs/plans/speed/measurements/plan3
BIN=target/release/470MI
PROVARI=/tmp/470M1-oracle/provari/target/release/provari
TB=/tmp/470M1-oracle/tablebases/3-4-5
WANT=f803b6aa76ef9e44aa88739973d52d76147450ae9365acf1e1ae98bf98c2d8a2
PROBE=/tmp/470M1-bins/plan3-probe/470MI
CALLS=/tmp/470M1-bins/plan3-calls/470MI
CAND=/tmp/470M1-bins/plan3-cand/470MI
CAND_OLD=/tmp/470M1-bins/plan3-cand-oldpgo/470MI
HEAD_NEW=/tmp/470M1-bins-headf/headf/470MI
LONG="1051b3d28a27 18985b7b1ff9 1afa6ba696a7 61e7a0c5244b 69b38a99ef0a 889610a7f3d7 8ac94bdaadd9 b9a7ed7eb368 c2bf494a61e0 db6a741c723f dd3f89766a40 dfc0cc9f9cf8"
SHORT="4445f150cfad 4610032faa96 ae8763570b09 c5809c3fdba1"
mkdir -p "$M/builds" "$M/identity" "$M/profile" "$M/calls" "$M/aa" "$M/ab"

for step in "$@"; do
  echo "=== $step $(date -u +%FT%TZ)"
  case $step in
  env)
    # The host and its pins, as plan 2 recorded them (PD19).
    python3 - "$M/env.json" "$BIN" "$PROVARI" <<'PY'
import json, os, platform, subprocess, sys
from pathlib import Path

def sh(*a):
    return subprocess.run(a, capture_output=True, text=True).stdout.strip()

def sha(p):
    import hashlib
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()

cg = Path("/sys/fs/cgroup/cpu.max")
env = {
    "date": subprocess.run(["date", "-u", "-Iseconds"], capture_output=True,
                           text=True).stdout.strip(),
    "host": platform.node(), "platform": platform.platform(),
    "machine": platform.machine(), "cpus_online": os.cpu_count(),
    "affinity": sorted(os.sched_getaffinity(0)), "nproc": int(sh("nproc")),
    "cpu_map": {"0": "Icestorm", "1": "Icestorm", "2": "Icestorm",
                "3": "Icestorm", "4": "Firestorm", "5": "Firestorm",
                "6": "Firestorm", "7": "Firestorm"},
    "cgroup_cpu_max": cg.read_text().strip() if cg.exists() else None,
    "mem_total_kb": int(next(l.split()[1] for l in open("/proc/meminfo")
                             if l.startswith("MemTotal"))),
    "page_size": os.sysconf("SC_PAGE_SIZE"),
    "rustc": sh("rustc", "--version"), "cargo": sh("cargo", "--version"),
    "oracle_commit": "b87d179c01ef8eae92a8ae93e4ca8b3df924dd71",
    "provari_version": sh(sys.argv[3], "--version"),
    "provari_sha256": sha(sys.argv[3]),
    "tablebase_manifest_sha256": sha(Path("/tmp/470M1-oracle/tablebases/3-4-5/3-4-5.atbw.md5")),
    "release_binary_sha256": sha(sys.argv[2]),
    "pgo": {"profile": "pgo/aarch64.profdata",
            "profdata_sha256": sha("pgo/aarch64.profdata")},
    "pmu_instructions_u": "unsupported (no PMU in this VM)",
    "pins": {"single_thread": "taskset -c 4 (Firestorm; cpu 0-3 are Icestorm here)",
             "defaults": "--threads 8, unpinned"},
    "host_note": "same CPU shape as speed plan 2; CPU 4 is a Firestorm core.",
}
Path(sys.argv[1]).write_text(json.dumps(env, indent=2) + "\n")
print(json.dumps(env, indent=2))
PY
    echo "rc=$?"
    ;;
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
  probe)
    # Step 1a build: a debug-info copy of the release binary so inline frames
    # (`combine`) resolve. Debug info does not change codegen; gate the .text
    # section and the counters against the release binary.
    python3 - "$M" "$PROBE" <<'PY'
import hashlib, json, os, shutil, subprocess, sys
from pathlib import Path
m, out = Path(sys.argv[1]), Path(sys.argv[2])
repo = Path.cwd()
root = out.parent
if root.exists():
    shutil.rmtree(root)
(root / "src").mkdir(parents=True)
subprocess.run(f"git archive HEAD | tar -x -C {root / 'src'}", shell=True, check=True)
subprocess.run([str(repo / "data/fetch.sh")], check=True)
for name in ("network.nnue", "model.json"):
    shutil.copy(repo / "data" / name, root / "src" / "data" / name)
flags = (f"-Cprofile-use={repo / 'pgo/aarch64.profdata'} -Cdebuginfo=2")
env = {**os.environ, "RUSTFLAGS": flags,
       "CARGO_PROFILE_RELEASE_DEBUG": "2",
       "CARGO_PROFILE_RELEASE_STRIP": "false",
       "CARGO_TARGET_DIR": str(root / "target")}
done = subprocess.run(["cargo", "build", "--release", "--features",
                       "bundled-data"], cwd=root / "src", env=env,
                      capture_output=True, text=True)
(root / "build.log").write_text(done.stdout + done.stderr)
if done.returncode:
    print(done.stdout + done.stderr)
    sys.exit(done.returncode)
shutil.copy(root / "target/release/470MI", out)
def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def text(p):
    return subprocess.run(["objcopy", "--only-section=.text", "-O", "binary",
                           str(p), "/dev/stdout"], capture_output=True).stdout
import re
warn = len(re.findall(r"(?im)^warning:.*(profdata|profile|hash mismatch)",
                      done.stderr))
info = {
    "binary_sha256": sha(out),
    "release_sha256": sha("target/release/470MI"),
    "text_sha256": hashlib.sha256(text(out)).hexdigest(),
    "release_text_sha256": hashlib.sha256(text("target/release/470MI")).hexdigest(),
    "text_identical": text(out) == text("target/release/470MI"),
    "rustflags": flags,
    "profile": "pgo/aarch64.profdata",
    "profile_sha256": sha("pgo/aarch64.profdata"),
    "mismatch_warnings": warn,
}
(m / "builds/probe.json").write_text(json.dumps(info, indent=2) + "\n")
print(json.dumps(info, indent=2))
# Debug info may move code layout; the identity gate is the counter A/B.
sys.exit(0 if warn == 0 else 1)
PY
    echo "rc=$?"
    ;;
  profile)
    # Step 1b: where the long cells' time goes, both sides, same cells.
    # The probe binary is the release binary with debug info only.
    python3 bench/profile.py record \
      --side ref "$PROVARI" provari --side cand "$PROBE" ours \
      --side-args ref "--guide model --seed 0 --tablebases $TB" \
      --cells dfc0cc9f9cf8 1051b3d28a27 --repeats 5 --cpu 4 \
      --raw /tmp/470M1-plan3-profile --out "$M/profile/record.json"; echo "rc=$?"
    ;;
  calls)
    # Step 1b: children per expansion and combine calls per node, a scratch
    # build, identity-gated to the release binary's counters.
    PGO_USE=pgo/aarch64.profdata scripts/build_bin.sh plan3-calls worktree \
      "$M/calls/calls.patch" >/dev/null && cp /tmp/470M1-bins/plan3-calls/build.json \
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
            c = row.get("combine_calls")
            kids = row.get("combine_children")
            expanded = row.get("expanded_children")
            rec[side]["combine_calls"] = c
            rec[side]["combine_children"] = kids
            rec[side]["expanded_children"] = expanded
            rec[side]["combine_calls_per_node"] = c / row["nodes"] if c else None
            rec[side]["children_per_expansion"] = expanded / row["expansions"] if expanded and row["expansions"] else None
            rec[side]["children_per_combine"] = kids / c if c else None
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
  aa)
    # Gate 5: the baseline against itself, per band.
    python3 bench/ab.py --side base "$BIN" --side aa "$BIN" \
      --cells $LONG --repeats 20 --cpu 4 --out "$M/aa/long.json"; echo "rc=$?"
    python3 bench/ab.py --side base "$BIN" --side aa "$BIN" \
      --cells $SHORT --repeats 5 --cpu 4 --out "$M/aa/short.json"; echo "rc=$?"
    ;;
  ab-v4)
    # V4 alone: the layout with the committed (HEAD) profile.
    python3 bench/ab.py --side base "$BIN" --side cand_old "$CAND_OLD" \
      --cells $LONG --repeats 20 --cpu 4 --out "$M/ab/v4-long.json"; echo "rc=$?"
    python3 bench/ab.py --side base "$BIN" --side cand_old "$CAND_OLD" \
      --cells $SHORT --repeats 5 --cpu 4 --out "$M/ab/v4-short.json"; echo "rc=$?"
    ;;
  ab-cand)
    # The plan's candidate: the layout with its own retrained profile.
    python3 bench/ab.py --side base "$BIN" --side cand "$CAND" \
      --cells $LONG --repeats 20 --cpu 4 --out "$M/ab/cand-long.json"; echo "rc=$?"
    python3 bench/ab.py --side base "$BIN" --side cand "$CAND" \
      --cells $SHORT --repeats 5 --cpu 4 --out "$M/ab/cand-short.json"; echo "rc=$?"
    ;;
  ab-headpgo)
    # Attribution: HEAD with a profile trained on HEAD, no layout.
    python3 bench/ab.py --side base "$BIN" --side head_new "$HEAD_NEW" \
      --cells $LONG --repeats 5 --cpu 4 --out "$M/ab/headpgo-long.json"; echo "rc=$?"
    python3 bench/ab.py --side base "$BIN" --side head_new "$HEAD_NEW" \
      --cells $SHORT --repeats 5 --cpu 4 --out "$M/ab/headpgo-short.json"; echo "rc=$?"
    ;;
  gates)
    python3 "$M/gates.py" "$M"; echo "rc=$?"
    ;;
  esac
done
echo "=== done $(date -u +%FT%TZ)"
