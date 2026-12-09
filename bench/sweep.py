"""Counter sweeps over (cell, seed) pairs, arms by environment, in parallel.

Phase 1 runs the base — no extra env — on every (cell, seed) at
`--evals BUDGET-MAX`; phase 2 runs each `--arm NAME VAR=VALUE...` on the
surviving pairs at `min(budget-factor × base child_evals, budget-max)`. Each
worker owns one CPU of `--cpus` and pins its runs to it; the count is
`min(len(cpus), floor((memory.max - anon - shmem - reserve-mb) / run-mb))`
off `--cgroup`'s `memory.max`/`memory.stat` (`max` or a missing file means
no limit, under one worker refuses before any run).

A run is `found`, `lost` (unproved at its budget), `wall` (unproved below
it, returncode 0) or `signal` (returncode < 0, treated like `wall`); a
returncode > 0 aborts (partial results, exit 1). Every wall/signal run
reruns alone on the first CPU (`attempt: 2, alone: true`); a second
wall/signal drops the (cell, seed) for every arm, as does a base `lost`.
Output: `results.json` (every run, the drops, per-arm node ratios over the
counted runs) and `ratios.md`, sorted by arm order, cell order, seed. It
books nothing and decides nothing: no geomean, no verdict.

Blind spots: walls under parallel load are recorded, never read; the
rusage fields runs.prove returns are cumulative across concurrent
children, so they are meaningless under parallel runs and are not stored;
the counters are a one-thread instrument — the caller passes
`--threads 1` in SHARED_ARGS.
"""

from __future__ import annotations

import argparse
import json
import os
import queue
import sys
import threading
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import runs  # noqa: E402
from run_bench import sha256  # noqa: E402

MB = 1024 * 1024
RUN_KEYS = ("found", "mate", "nodes", "child_evals", "expansions",
            "seed", "memo_mb", "ms", "wall_s", "returncode")


def parse_cpus(text: str) -> list[int]:
    """Parse a taskset CPU list: '1-7', '1,3,5', '0-3,5'."""
    cpus = []
    for part in text.split(","):
        part = part.strip()
        if "-" in part:
            lo, hi = part.split("-", 1)
            cpus.extend(range(int(lo), int(hi) + 1))
        elif part:
            cpus.append(int(part))
    if not cpus:
        raise ValueError(f"empty cpu list {text!r}")
    return cpus


def _memory_stat(cgroup_dir: Path) -> tuple[int | None, int, int]:
    """(memory.max bytes or None, anon, shmem) off the cgroup."""
    try:
        text = (cgroup_dir / "memory.max").read_text().strip()
        memory_max = None if text == "max" else int(text)
    except (FileNotFoundError, ValueError):
        memory_max = None
    anon = shmem = 0
    try:
        for line in (cgroup_dir / "memory.stat").read_text().splitlines():
            key, value = line.split()
            if key == "anon":
                anon = int(value)
            elif key == "shmem":
                shmem = int(value)
    except FileNotFoundError:
        pass
    return memory_max, anon, shmem


def workers(cpus: list[int], cgroup_dir, run_mb: int,
            reserve_mb: int) -> int:
    """How many parallel runs fit: CPUs, and the cgroup's free memory."""
    memory_max, anon, shmem = _memory_stat(Path(cgroup_dir))
    if memory_max is None:
        return len(cpus)
    free = memory_max - anon - shmem - reserve_mb * MB
    return min(len(cpus), free // (run_mb * MB))


def _classify(row: dict, budget: int) -> str:
    if row["returncode"] > 0:
        return "error"
    if row["returncode"] < 0:
        return "signal"
    if row.get("found"):
        return "found"
    if (row.get("child_evals") or 0) >= budget:
        return "lost"
    return "wall"


class Abort(Exception):
    """A run returned > 0: write partial results and exit 1."""


def _run_parallel(jobs, cpus: list[int], count: int, record, binary,
                  progress):
    """Run `jobs` (dicts with fen, args, env) over `count` worker threads,
    each owning cpus[i]; `record(job, row)` files each result."""
    todo = queue.Queue()
    for job in jobs:
        todo.put(job)

    def work(cpu):
        while True:
            try:
                job = todo.get_nowait()
            except queue.Empty:
                return
            job["cpu"] = cpu
            try:
                row = runs.prove(binary, job["fen"], job["args"],
                                 cpu=cpu, env=job.get("env"))
            except Exception as exc:  # a binary that prints no JSON
                row = {"returncode": 1, "stderr": f"sweep: {exc}",
                       "child_evals": None}
            record(job, row)
            progress(job, row)
            todo.task_done()

    threads = [threading.Thread(target=work, args=(str(cpus[i]),))
               for i in range(min(count, len(jobs)))]
    for t in threads:
        t.start()
    for t in threads:
        t.join()


def _sweep(args, cells, arms) -> int:
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    cpus = parse_cpus(args.cpus)
    cgroup_dir = Path(args.cgroup)
    memory_max, anon, shmem = _memory_stat(cgroup_dir)
    count = workers(cpus, cgroup_dir, args.run_mb, args.reserve_mb)
    worker_record = {
        "cpus": cpus, "cgroup": str(cgroup_dir),
        "memory_max": memory_max, "anon": anon, "shmem": shmem,
        "run_mb": args.run_mb, "reserve_mb": args.reserve_mb,
        "workers": count,
    }
    if count < 1:
        print("sweep: cgroup memory fits 0 workers "
              f"({json.dumps(worker_record)})", file=sys.stderr)
        return 2
    results = {
        "bin": str(args.bin), "bin_sha256": sha256(Path(args.bin)),
        "shared_args": args.shared, "seeds": args.seeds,
        "cells": cells,
        "arms": {name: env for name, env in arms},
        "budget_max": args.budget_max,
        "budget_factor": args.budget_factor,
        "workers": worker_record,
        "started": datetime.now(timezone.utc).isoformat(),
        "runs": [], "dropped": [], "ratios": {},
    }
    cell_index = {c["id"]: i for i, c in enumerate(cells)}
    arm_names = ["base"] + [name for name, _ in arms]
    arm_env = {"base": {}} | dict(arms)
    lock = threading.Lock()
    rows = results["runs"]

    def progress(job, row):
        print(f"{job['arm']} {job['cell']} seed={job['seed']} "
              f"attempt={job['attempt']} -> {job['stop']} "
              f"(child_evals={row.get('child_evals')})", flush=True)

    def record(job, row):
        entry = {k: row.get(k) for k in RUN_KEYS}
        entry.update({"arm": job["arm"], "cell": job["cell"],
                      "seed": job["seed"], "budget": job["budget"],
                      "env": job.get("env") or {},
                      "cpu": job["cpu"], "attempt": job["attempt"],
                      "alone": job["alone"], "stop": job["stop"],
                      "excluded": False})
        if row["returncode"] != 0 and row.get("stderr"):
            entry["stderr"] = row["stderr"]
        with lock:
            rows.append(entry)

    def drop(cell_id, seed, reason):
        results["dropped"].append({"cell": cell_id, "seed": seed,
                                   "reason": reason})
        with lock:
            for entry in rows:
                if entry["cell"] == cell_id and entry["seed"] == seed:
                    entry["excluded"] = True
        print(f"dropped {cell_id} seed={seed}: {reason}", flush=True)

    def phase(phase_arms, pairs, budget_of):
        """Run phase_arms × pairs in parallel, then alone reruns."""
        jobs = []
        for arm in phase_arms:
            for cell_id, seed in pairs:
                job = {"arm": arm, "cell": cell_id, "seed": seed,
                       "fen": by_id[cell_id], "env": arm_env[arm],
                       "budget": budget_of(arm, cell_id, seed),
                       "attempt": 1, "alone": False,
                       "cpu": cpus[0]}
                job["args"] = args.shared + ["--seed", str(seed),
                                             "--evals", str(job["budget"])]
                jobs.append(job)
        aborted = []

        def record_checked(job, row):
            job["stop"] = _classify(row, job["budget"])
            if job["stop"] == "error":
                aborted.append((job, row))
            record(job, row)

        _run_parallel(jobs, cpus, count, record_checked, args.bin, progress)
        if aborted:
            job, row = aborted[0]
            _write(out_dir, results, cells, arm_names, cell_index, finished=False)
            print(f"sweep: run aborted rc={row['returncode']}: "
                  f"{job['arm']} {job['cell']} seed={job['seed']}\n"
                  f"{row.get('stderr')}", file=sys.stderr)
            raise Abort()
        # Alone reruns on the first CPU, serially.
        retry = [j for j in jobs if j["stop"] in ("wall", "signal")]
        for job in retry:
            job2 = dict(job, attempt=2, alone=True, cpu=cpus[0])
            row = runs.prove(args.bin, job2["fen"], job2["args"],
                             cpu=cpus[0], env=job2.get("env"))
            job2["stop"] = _classify(row, job2["budget"])
            if job2["stop"] == "error":
                record(job2, row)
                _write(out_dir, results, cells, arm_names, cell_index, finished=False)
                print(f"sweep: run aborted rc={row['returncode']}: "
                      f"{job2['arm']} {job2['cell']} seed={job2['seed']}\n"
                      f"{row.get('stderr')}", file=sys.stderr)
                raise Abort()
            record(job2, row)
            progress(job2, row)
            if job2["stop"] in ("wall", "signal"):
                drop(job2["cell"], job2["seed"],
                     f"wall-twice (arm {job2['arm']})")
        return [p for p in pairs if not _dropped(results, p[0], p[1])]

    by_id = {c["id"]: c["fen"] for c in cells}
    pairs = [(c["id"], s) for c in cells for s in args.seeds]

    # Phase 1: the base at budget-max.
    survivors = phase(["base"], pairs,
                      lambda arm, cell, seed: args.budget_max)
    # A base `lost` censors its pair for every arm.
    for entry in list(rows):
        if (entry["arm"] == "base" and entry["stop"] == "lost"
                and not _dropped(results, entry["cell"], entry["seed"])):
            drop(entry["cell"], entry["seed"], "base-censored")
    survivors = [p for p in survivors
                 if not _dropped(results, p[0], p[1])]
    base_evals = {(e["cell"], e["seed"]): e["child_evals"]
                  for e in rows
                  if e["arm"] == "base" and e["stop"] == "found"
                  and not e["excluded"]}

    # Phase 2: each arm on the surviving pairs.
    def arm_budget(arm, cell_id, seed):
        base = base_evals.get((cell_id, seed))
        if base is None:
            return args.budget_max
        return min(int(args.budget_factor * base), args.budget_max)

    if arms:
        survivors = phase([name for name, _ in arms], survivors, arm_budget)

    _write(out_dir, results, cells, arm_names, cell_index, finished=True)
    return 0


def _dropped(results, cell_id, seed):
    return any(d["cell"] == cell_id and d["seed"] == seed
               for d in results["dropped"])


def _write(out_dir: Path, results, cells, arm_names, cell_index,
           finished: bool):
    order = {name: i for i, name in enumerate(arm_names)}
    results["runs"].sort(key=lambda e: (order[e["arm"]],
                                        cell_index[e["cell"]],
                                        e["seed"], e["attempt"]))
    # Ratios over the counted runs only.
    base = {(e["cell"], e["seed"]): e for e in results["runs"]
            if e["arm"] == "base" and not e["excluded"]
            and e["stop"] == "found"}
    ratios = {}
    for arm in arm_names[1:]:
        per = {}
        for cell in cells:
            per_seed = {}
            for seed in results["seeds"]:
                counted = [e for e in results["runs"]
                           if e["arm"] == arm and e["cell"] == cell["id"]
                           and e["seed"] == seed and not e["excluded"]]
                if not counted:
                    per_seed[str(seed)] = None
                    continue
                e = counted[-1]
                b = base.get((cell["id"], seed))
                if b is None:
                    per_seed[str(seed)] = None
                elif e["stop"] == "found":
                    per_seed[str(seed)] = e["nodes"] / b["nodes"]
                elif e["stop"] == "lost":
                    per_seed[str(seed)] = "lost"
                else:
                    per_seed[str(seed)] = None
            per[cell["id"]] = per_seed
        ratios[arm] = per
    results["ratios"] = ratios
    if finished:
        results["finished"] = datetime.now(timezone.utc).isoformat()
    (out_dir / "results.json").write_text(
        json.dumps(results, indent=2) + "\n")
    # ratios.md: one cells × seeds table per arm.
    lines = ["# Ratios (arm nodes / base nodes)", ""]
    for arm in arm_names[1:]:
        lines.append(f"## {arm}")
        header = "| cell | " + " | ".join(str(s) for s in results["seeds"]) + " |"
        lines += [header, "| --- |" + " --- |" * len(results["seeds"])]
        for cell in cells:
            row = [f"`{cell['id']}`"]
            for seed in results["seeds"]:
                value = ratios[arm][cell["id"]].get(str(seed))
                if isinstance(value, float):
                    row.append(f"{value:.4f}")
                elif value is None:
                    row.append("—")
                else:
                    row.append(str(value))
            lines.append("| " + " | ".join(row) + " |")
        lines.append("")
    (out_dir / "ratios.md").write_text("\n".join(lines) + "\n")


def _parse_arm(tokens: list[str]) -> tuple[str, dict] | None:
    name, pairs = tokens[0], tokens[1:]
    for pair in pairs:
        if "=" not in pair:
            print(f"sweep: malformed --arm value {pair!r} "
                  "(want VAR=VALUE)", file=sys.stderr)
            return None
    env = {}
    for pair in pairs:
        var, _, value = pair.partition("=")
        env[var] = value
    return name, env


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--bin", required=True)
    parser.add_argument("--cells", nargs="+", required=True)
    parser.add_argument("--seeds", nargs="+", type=int, required=True)
    parser.add_argument("--arm", nargs="+", action="append", default=[],
                        metavar=("NAME", "VAR=VALUE"))
    parser.add_argument("--cpus", required=True)
    parser.add_argument("--budget-max", type=int, required=True)
    parser.add_argument("--budget-factor", type=float, default=3)
    parser.add_argument("--run-mb", type=int, default=768)
    parser.add_argument("--reserve-mb", type=int, default=1024)
    parser.add_argument("--cgroup", default="/sys/fs/cgroup")
    parser.add_argument("--out", required=True)
    parser.add_argument("shared", nargs=argparse.REMAINDER)
    args = parser.parse_args(argv)

    shared = args.shared
    if shared and shared[0] == "--":
        shared = shared[1:]
    args.shared = shared
    if "--seed" in shared or "--evals" in shared:
        print("sweep: SHARED_ARGS must not carry --seed or --evals",
              file=sys.stderr)
        return 2
    cells = []
    for spec in args.cells:
        cells.extend(runs.cells(spec))
    seen, arms = set(), []
    for tokens in args.arm:
        parsed = _parse_arm(tokens)
        if parsed is None:
            return 2
        name, env = parsed
        if name == "base" or name in seen:
            print(f"sweep: duplicate or reserved arm name {name!r}",
                  file=sys.stderr)
            return 2
        for var in env:
            if var in os.environ:
                print(f"sweep: arm variable {var} is already set in the "
                      "inherited environment", file=sys.stderr)
                return 2
        seen.add(name)
        arms.append((name, env))
    try:
        return _sweep(args, cells, arms)
    except Abort:
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
