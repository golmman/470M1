#!/usr/bin/env bash
# Train a profile-guided-build profile for 470MI and merge it into
# $PGO_DIR/FAMILY.profdata (PGO_DIR defaults to pgo/), with FAMILY.json
# beside it (toolchain, training list digest, per-run records, digests).
#
# Usage: pgo_train.sh FAMILY REV|worktree
#
# Builds $BINS/pgo-gen-FAMILY via build_bin.sh with PGO_GENERATE pointed at
# its own `gen` dir (build-time .profraw files from build scripts land there
# and are never merged), then runs $PGO_TRAIN (default pgo/train.json) one
# process at a time, unpinned, each run with LLVM_PROFILE_FILE=<runs>/%p.profraw
# so every process writes exactly its own file. Merging uses the rustup
# llvm-tools llvm-profdata at $(rustc --print sysroot), never a PATH lookup;
# LLVM_PROFDATA overrides the path. Its `LLVM version X.Y.Z` must equal
# rustc -vV's before anything builds; a missing tool or a version mismatch
# is exit 2, a failed or file-less training run is exit 1 and nothing is
# written to PGO_DIR.
#
# PGO_GEN_BIN=PATH skips the instrumented build and trains that binary
# instead (stub tests, re-merges).
set -euo pipefail

REPO=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
BINS=${BINS:-/tmp/470M1-bins}
PGO_DIR=${PGO_DIR:-$REPO/pgo}
PGO_TRAIN=${PGO_TRAIN:-$REPO/pgo/train.json}

usage() {
    echo "usage: pgo_train.sh FAMILY REV|worktree" >&2
    exit 2
}

[ "$#" -eq 2 ] || usage
FAMILY=$1
REV=$2
case "$FAMILY" in *[!A-Za-z0-9._-]*|"") usage ;; esac

LLVM_PROFDATA=${LLVM_PROFDATA:-}
if [ -z "$LLVM_PROFDATA" ]; then
    SYSROOT=$(rustc --print sysroot)
    HOST=$(rustc -vV | sed -n 's/^host: //p')
    LLVM_PROFDATA="$SYSROOT/lib/rustlib/$HOST/bin/llvm-profdata"
fi
if [ ! -x "$LLVM_PROFDATA" ]; then
    echo "pgo_train.sh: llvm-profdata missing or not executable: $LLVM_PROFDATA" >&2
    exit 2
fi
# `llvm-profdata --version` prints e.g. "LLVM version 23.1.5-rust-1.100.0-stable";
# compare the bare X.Y.Z with rustc -vV's "LLVM version: X.Y.Z".
TOOL_VER=$("$LLVM_PROFDATA" --version |
    sed -n 's/.*LLVM version \([0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\).*/\1/p' |
    head -n 1)
RUSTC_VER=$(rustc -vV |
    sed -n 's/^LLVM version: \([0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\).*/\1/p')
if [ -z "$TOOL_VER" ] || [ "$TOOL_VER" != "$RUSTC_VER" ]; then
    echo "pgo_train.sh: llvm-profdata LLVM ${TOOL_VER:-unknown} != rustc LLVM ${RUSTC_VER:-unknown}" >&2
    exit 2
fi

GEN_NAME="pgo-gen-$FAMILY"
GEN_DIR="$BINS/$GEN_NAME"
RUNS_DIR="$GEN_DIR/runs"
if [ -n "${PGO_GEN_BIN:-}" ]; then
    if [ ! -x "$PGO_GEN_BIN" ]; then
        echo "pgo_train.sh: PGO_GEN_BIN not executable: $PGO_GEN_BIN" >&2
        exit 2
    fi
    BIN=$(cd "$(dirname "$PGO_GEN_BIN")" && pwd -P)/$(basename "$PGO_GEN_BIN")
else
    PGO_GENERATE="$GEN_DIR/gen" "$REPO/scripts/build_bin.sh" "$GEN_NAME" "$REV"
    BIN="$GEN_DIR/470MI"
fi

rm -rf "$RUNS_DIR"
mkdir -p "$RUNS_DIR"

REPO="$REPO" FAMILY="$FAMILY" REV="$REV" BIN="$BIN" GEN_DIR="$GEN_DIR" \
    RUNS_DIR="$RUNS_DIR" PGO_DIR="$PGO_DIR" PGO_TRAIN="$PGO_TRAIN" \
    LLVM_PROFDATA="$LLVM_PROFDATA" TOOL_VER="$TOOL_VER" \
    python3 - <<'PY'
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

env = os.environ
repo = Path(env["REPO"])
family, rev, bin_ = env["FAMILY"], env["REV"], env["BIN"]
gen_dir, runs_dir = Path(env["GEN_DIR"]), Path(env["RUNS_DIR"])
out_dir, train_path = Path(env["PGO_DIR"]), Path(env["PGO_TRAIN"]).resolve()
profdata_tool, tool_ver = env["LLVM_PROFDATA"], env["TOOL_VER"]


def run(*args):
    return subprocess.run(args, capture_output=True, text=True, check=True,
                          cwd=repo).stdout.strip()


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


train = json.loads(train_path.read_text())
common = train.get("common", [])
entries = train["runs"]

runs = []
ok = True
for e in entries:
    argv = [bin_, "prove", e["fen"], *common, *e.get("args", [])]
    run_env = dict(env)
    run_env["LLVM_PROFILE_FILE"] = str(runs_dir / "%p.profraw")
    proc = subprocess.Popen(argv, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, text=True, env=run_env)
    out, err = proc.communicate()
    last = None
    for line in reversed(out.splitlines()):
        line = line.strip()
        if line.startswith("{"):
            try:
                last = json.loads(line)
            except json.JSONDecodeError:
                continue
            break
    profraw = f"{proc.pid}.profraw"
    exists = (runs_dir / profraw).is_file()
    runs.append({
        "id": e.get("id"),
        "args": e.get("args", []),
        "pid": proc.pid,
        "exit": proc.returncode,
        "found": last.get("found") if last else None,
        "nodes": last.get("nodes") if last else None,
        "ms": last.get("ms") if last else None,
        "profraw": profraw,
        "profraw_exists": exists,
    })
    if proc.returncode != 0 or not exists:
        ok = False

profraw_files = sorted(runs_dir.glob("*.profraw"))
if not ok or len(profraw_files) != len(runs):
    print(f"pgo_train.sh: training failed ({len(profraw_files)} .profraw "
          f"files for {len(runs)} runs, failures recorded above)", file=sys.stderr)
    sys.exit(1)

out_dir.mkdir(parents=True, exist_ok=True)
out_profdata = out_dir / f"{family}.profdata"
subprocess.run([profdata_tool, "merge", "-o", str(out_profdata),
                *[str(p) for p in profraw_files]], check=True)

source = {"rev": rev}
if rev == "worktree":
    source["commit"] = run("git", "rev-parse", "HEAD")
    source["dirty"] = len(run("git", "status", "--porcelain").splitlines())
else:
    source["commit"] = run("git", "rev-parse", f"{rev}^{{commit}}")

gen = {"bin": bin_, "binary_sha256": sha256(bin_)}
build_json = gen_dir / "build.json"
if not env.get("PGO_GEN_BIN") and build_json.is_file():
    gen["build_binary_sha256"] = json.loads(
        build_json.read_text()).get("binary_sha256")

meta = {
    "family": family,
    "date": run("date", "-Iseconds"),
    "source": source,
    "rustc": run("rustc", "-vV").splitlines(),
    "llvm_profdata": {"path": profdata_tool, "version": tool_ver},
    "train": {"path": str(train_path), "sha256": sha256(train_path)},
    "gen": gen,
    "runs": runs,
    "profraw_files": len(profraw_files),
    "profdata_sha256": sha256(out_profdata),
    "profdata_bytes": out_profdata.stat().st_size,
}
(out_dir / f"{family}.json").write_text(json.dumps(meta, indent=2) + "\n")
print(json.dumps(meta, indent=2))
PY
