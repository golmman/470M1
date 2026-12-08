#!/usr/bin/env bash
# Build a 470MI binary from a revision or the worktree, into $BINS/NAME.
#
# Usage: build_bin.sh NAME REV|worktree [PATCH...]
#
# REV other than `worktree` is exported with `git archive`; `worktree` copies
# every tracked and untracked-but-not-ignored file. PATCH files apply with
# `patch -p1` before the build. data/fetch.sh runs first; the pinned
# data/network.nnue and data/model.json are copied into the export. The build
# is `cargo build --release --features bundled-data` with CARGO_TARGET_DIR
# kept across rebuilds under $BINS/NAME/target (BINS defaults to
# /tmp/470M1-bins). The binary lands at $BINS/NAME/470MI with a build.json
# (source, patch digests, rustc/cargo versions, binary digest, seconds).
#
# Blind spots: the digest covers this build, not equivalence of two builds;
# `worktree` includes untracked files a clean clone would not have; build
# seconds mix download, compile and link on a shared cache.
set -euo pipefail

REPO=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
BINS=${BINS:-/tmp/470M1-bins}

usage() {
    echo "usage: build_bin.sh NAME REV|worktree [PATCH...]" >&2
    exit 2
}

[ "$#" -ge 2 ] || usage
NAME=$1
REV=$2
shift 2
case "$NAME" in *[!A-Za-z0-9._-]*|"") usage ;; esac

DIR="$BINS/$NAME"
mkdir -p "$DIR"
rm -rf "$DIR/src"
mkdir -p "$DIR/src"

PATCHES=()
for p in "$@"; do
    PATCHES+=("$(readlink -f "$p")")
done

cd "$REPO"
if [ "$REV" = "worktree" ]; then
    # The list still names files deleted in the worktree until the deletion is
    # committed; tar cannot stat those, so keep only paths that exist.
    git ls-files -co --exclude-standard -z |
        while IFS= read -r -d '' f; do [ -f "$f" ] && printf '%s\0' "$f"; done |
        tar --null -T - -cf - | tar -x -C "$DIR/src"
else
    git archive "$REV" | tar -x -C "$DIR/src"
fi

for p in "${PATCHES[@]:-}"; do
    [ -n "$p" ] || continue
    patch -p1 -d "$DIR/src" < "$p"
done

"$REPO/data/fetch.sh"
cp "$REPO/data/network.nnue" "$REPO/data/model.json" "$DIR/src/data/"

cd "$DIR/src"
start=$(date +%s)
CARGO_TARGET_DIR="$DIR/target" cargo build --release --features bundled-data
end=$(date +%s)
cp "$DIR/target/release/470MI" "$DIR/470MI"

python3 - "$REPO" "$DIR" "$NAME" "$REV" "$((end - start))" "${PATCHES[@]:-}" <<'PY'
import hashlib
import json
import subprocess
import sys
from pathlib import Path

repo, dir_, name, rev, seconds = sys.argv[1], Path(sys.argv[2]), sys.argv[3], sys.argv[4], int(sys.argv[5])
patches = [p for p in sys.argv[6:] if p]

def run(*args):
    return subprocess.run(args, capture_output=True, text=True, check=True,
                          cwd=repo).stdout.strip()

def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

source = {"rev": rev}
if rev == "worktree":
    source["commit"] = run("git", "rev-parse", "HEAD")
    source["dirty"] = len(run("git", "status", "--porcelain").splitlines())
else:
    source["commit"] = run("git", "rev-parse", f"{rev}^{{commit}}")

binary = dir_ / "470MI"
out = {
    "name": name,
    "date": run("date", "-Iseconds"),
    "source": source,
    "patches": [{"path": p, "sha256": sha256(p)} for p in patches],
    "features": ["bundled-data"],
    "rustc": run("rustc", "--version"),
    "cargo": run("cargo", "--version"),
    "binary_sha256": sha256(binary),
    "binary_bytes": binary.stat().st_size,
    "build_seconds": seconds,
}
(dir_ / "build.json").write_text(json.dumps(out, indent=2) + "\n")
print(json.dumps(out, indent=2))
PY
