"""Shared one-process run helpers for the bench tools.

`prove` runs one `470MI prove` (under `taskset -c CPU` when asked and
available) and parses the last JSON line plus `getrusage` child deltas;
`line` runs `470MI line`; `cells` resolves a cell spec (`SET.json[:strong|
held-out|all]`, `id=FEN`, a cell id or unique id prefix, or a corpus name).

Blind spots: wall time on a shared host; `minflt` counts the process's
children cumulatively so callers must not run other children between the two
`getrusage` reads; a spec prefix must be unique across corpus + sets or it
is an error.
"""

from __future__ import annotations

import json
import os
import resource
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from run_bench import last_json, sha256  # noqa: E402,F401

COUNTER_KEYS = ("found", "mate", "nodes", "child_evals", "expansions",
                "seed", "memo_mb")


def _rusage():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_minflt, usage.ru_utime, usage.ru_stime


def prove(binary, fen: str, args: list[str], cpu: str | int | None = None,
          env: dict | None = None) -> dict:
    """Run `binary prove FEN ARGS` once and return counters plus resources.

    `cpu` is a taskset CPU list ("1", "0-3", "0,2"); None runs unpinned.
    `env` merges over `os.environ` for this child only."""
    binary = str(binary)
    argv = [binary, "prove", fen, *args]
    pinned = False
    if cpu is not None and shutil.which("taskset"):
        argv = ["taskset", "-c", str(cpu), *argv]
        pinned = True
    child_env = {**os.environ, **env} if env else None
    before = _rusage()
    start = time.monotonic()
    done = subprocess.run(argv, capture_output=True, text=True, check=False,
                          env=child_env)
    wall = time.monotonic() - start
    after = _rusage()
    row = last_json(done.stdout)
    out = {k: row.get(k) for k in COUNTER_KEYS}
    out["ms"] = row.get("ms")
    out["threads"] = (row.get("config") or {}).get("threads")
    out["wall_s"] = wall
    out["minflt"] = after[0] - before[0]
    out["utime_s"] = after[1] - before[1]
    out["stime_s"] = after[2] - before[2]
    out["returncode"] = done.returncode
    out["pinned"] = pinned
    out["cpu"] = cpu
    out["stderr"] = done.stderr.strip()[-2000:] or None
    if "--proofs" in args:
        path = Path(args[args.index("--proofs") + 1])
        if path.is_file():
            out["proof_sha256"] = sha256(path)
    return out


def line(binary, proof, moves=()) -> dict:
    """Run `binary line PROOF MOVES...` and return its last JSON line."""
    argv = [str(binary), "line", str(proof), *[str(m) for m in moves]]
    done = subprocess.run(argv, capture_output=True, text=True, check=False)
    if done.returncode != 0:
        raise RuntimeError(
            f"{argv} exited {done.returncode}: {done.stderr.strip()}")
    return last_json(done.stdout)


def _spec_file(spec: str):
    """Resolve `PATH.json[:part]` to a path and a strong/held-out/all part."""
    path_text, _, part = spec.partition(":")
    if part in ("strong", "held-out", "held_out", "all"):
        return Path(path_text), part.replace("_", "-")
    return Path(spec), "all"


def cells(spec: str) -> list[dict]:
    """Resolve one spec into [{"id", "fen"}] entries."""
    if "=" in spec and not spec.endswith(".json"):
        cell_id, fen = spec.split("=", 1)
        return [{"id": cell_id, "fen": fen}]
    if spec.endswith(".json") or ".json:" in spec:
        path, part = _spec_file(spec)
        data = json.loads(path.read_text())
        by_id = {c["id"]: c for c in data["cells"]}
        if part == "all":
            return [dict(c) for c in data["cells"]]
        return [dict(by_id[i]) for i in data[part.replace("-", "_")]]
    # Bare token: corpus name, exact id, or unique id prefix.
    corpus = json.loads((HERE / "corpus.json").read_text())
    known = {corpus["core"]["id"]: corpus["core"]["fen"]}
    for path in sorted((HERE / "sets").glob("*.json")):
        data = json.loads(path.read_text())
        for c in data["cells"]:
            known.setdefault(c["id"], c["fen"])
    if spec in known:
        return [{"id": spec, "fen": known[spec]}]
    matches = sorted(i for i in known if i.startswith(spec))
    if len(matches) == 1:
        return [{"id": matches[0], "fen": known[matches[0]]}]
    if not matches:
        raise SystemExit(f"runs: unknown cell {spec!r}")
    raise SystemExit(f"runs: ambiguous cell {spec!r}: {matches}")
