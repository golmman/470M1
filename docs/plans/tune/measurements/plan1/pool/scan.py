"""One-off (tune plan 1, step 1): re-derive the plan session's unscored pool.

Runs `close` at seed 0, `--evals 200000000`, on the 164 high200 cells outside
every set and the calibration list, and on the 56 unique `atomic_solver`
`Win` fixtures (pin 14abcf2), four processes at a time under taskset. The
plan session's probe was not saved; `bench/sweep.py` did not exist yet, so
no tool fits. Writes `scan.json` (one row per cell). Counters only; walls
recorded, never read; a wall stop (unproved below 200M) is rerun alone.
Blind spots: seed 0 only; a cell unproved at 200M may prove later.
"""
import json, subprocess, sys, itertools, threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
sys.path.insert(0, str(REPO / "bench"))
from run_bench import universe, last_json  # noqa: E402

BIN = "/tmp/470M1-bins/close/470MI"
AS = Path("/tmp/atomic_solver/tests/fixtures")
EVALS = 200_000_000
ARGS = ["--seconds", "40", "--memory", "192", "--json", "--threads", "1",
        "--seed", "0", "--evals", str(EVALS)]


def pool():
    cells, cal = universe(REPO / "bench/corpus.json", REPO / "bench/high200.jsonl")
    inset = set()
    for s in ("goal-v1", "best-v1", "matched-v1", "guard"):
        inset |= {c["id"] for c in json.loads((REPO / f"bench/sets/{s}.json").read_text())["cells"]}
    h = [json.loads(l) for l in (REPO / "bench/high200.jsonl").read_text().splitlines()]
    return [{"id": c["id"], "fen": c["fen"], "group": "pool"} for c in h
            if c["id"] not in inset and c["id"] not in cal]


def solver_wins():
    seen, out = {}, []
    for f in ("decisive_positions.txt", "decisive_remaining.txt",
              "move_order_positions.txt", "positions.txt", "smoke_positions.txt"):
        for line in (AS / f).read_text().splitlines():
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            p = line.split(";")
            name, fen, exp = (None, p[0], p[1]) if f == "positions.txt" else (p[0], p[1], p[2])
            if exp != "Win":
                continue
            key = " ".join(fen.split()[:4])
            if key in seen:
                if seen[key]["name"] is None and name:
                    seen[key]["name"] = name
                seen[key]["sources"].append(f)
                continue
            seen[key] = {"name": name, "fen": fen, "sources": [f]}
            out.append(seen[key])
    return [{"id": f"as-{r['name']}", "fen": r["fen"], "group": "as",
             "sources": r["sources"]} for r in out]


lock = threading.Lock()
free = list(range(1, 5))


def run(cell, cpu=None):
    with lock:
        mine = cpu if cpu is not None else free.pop()
    try:
        p = subprocess.run(["taskset", "-c", str(mine), BIN, "prove", cell["fen"], *ARGS],
                           capture_output=True, text=True)
    finally:
        if cpu is None:
            with lock:
                free.append(mine)
    row = last_json(p.stdout) if p.stdout.strip() else {}
    out = {**cell, "rc": p.returncode, "found": row.get("found"), "mate": row.get("mate"),
           "nodes": row.get("nodes"), "child_evals": row.get("child_evals"),
           "expansions": row.get("expansions"), "ms": row.get("ms"), "cpu": mine,
           "stderr": p.stderr.strip()[-500:] or None}
    evals = out["child_evals"] or 0
    out["stop"] = ("found" if out["found"] else "evals" if evals >= EVALS
                   else "error" if p.returncode else "wall")
    print(json.dumps({k: out[k] for k in ("id", "stop", "child_evals", "ms")}), flush=True)
    return out


def main():
    cells = pool() + solver_wins()
    print(len(cells), "cells", flush=True)
    with ThreadPoolExecutor(4) as ex:
        rows = list(ex.map(run, cells))
    for i, r in enumerate(rows):
        if r["stop"] == "wall":
            again = run({k: r[k] for k in ("id", "fen", "group") if k in r} |
                        ({"sources": r["sources"]} if "sources" in r else {}), cpu=1)
            again["first_wall"] = {"child_evals": r["child_evals"], "ms": r["ms"]}
            rows[i] = again
    (HERE / "scan.json").write_text(json.dumps(
        {"binary": BIN, "args": ARGS, "rows": rows}, indent=1) + "\n")
    print("done")


if __name__ == "__main__":
    main()
