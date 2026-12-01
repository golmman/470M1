#!/usr/bin/env python3
"""`guided` plan8: the reference-only provari configuration grid.

Round-robin per cell over the `goal-v1` strong 20 at cap 10 s, memory
192 MB, seed 0.  3 repeats at one thread, 5 above.  Reference side only:
no candidate binary is run here.  Writes `grid-runs.json`, `grid.json`
and, from the pre-registered rule of plan8 step 3, `choice.json`.

Usage:
  python3 docs/plans/guided/measurements/plan8/grid.py [--resume]
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import statistics
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
sys.path.insert(0, str(REPO / "bench"))
sys.dont_write_bytecode = True
import run_bench as bench  # noqa: E402

PROVARI = "/tmp/470M1-oracle/provari/target/release/provari"
TABLEBASES = "/tmp/470M1-oracle/tablebases/3-4-5"
SET = REPO / "bench/sets/goal-v1.json"
SECONDS = 10.0
MEMORY = 192
SEED = 0
SPREAD_UNSTABLE = 0.20
UNSTABLE_LIMIT = 4

CONFIGS = (
    # id, guide, threads, tablebases, repeats
    ("h1", "hand", 1, None, 3),
    ("m1", "model", 1, None, 3),
    ("m1t", "model", 1, TABLEBASES, 3),
    ("m2t", "model", 2, TABLEBASES, 5),
    ("m4t", "model", 4, TABLEBASES, 5),
)


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def geomean(values):
    values = [v for v in values if v > 0]
    if not values:
        return None
    return math.exp(sum(math.log(v) for v in values) / len(values))


def median(xs):
    return statistics.median(xs)


def spread(xs):
    m = median(xs)
    return (max(xs) - min(xs)) / m if m > 0 else 0.0


def last_json(text: str) -> dict:
    for line in reversed(text.splitlines()):
        line = line.strip()
        if line.startswith("{"):
            try:
                return json.loads(line)
            except json.JSONDecodeError:
                continue
    return {}


def command(fen: str, guide: str, threads: int, tablebases: str | None) -> list[str]:
    cmd = [PROVARI, "prove", fen, "--seconds", str(int(SECONDS)),
           "--memory", str(MEMORY), "--guide", guide, "--seed", str(SEED),
           "--json"]
    if threads > 1:
        cmd += ["--threads", str(threads)]
    if tablebases:
        cmd += ["--tablebases", tablebases]
    return cmd


def run(cmd: list[str]) -> dict:
    started = time.perf_counter()
    proc = subprocess.run(cmd, capture_output=True, text=True,
                          timeout=SECONDS + 120, check=False)
    wall = time.perf_counter() - started
    payload = last_json(proc.stdout + proc.stderr)
    return {
        "wall_s": round(wall, 4),
        "returncode": proc.returncode,
        "found": bool(payload.get("found")),
        "mate": payload.get("mate"),
        "nodes": payload.get("nodes"),
        "error": payload.get("error"),
    }


def cells() -> list[dict]:
    data = json.loads(SET.read_text())
    cells, calibration = bench.universe(REPO / "bench/corpus.json",
                                        REPO / "bench/high200.jsonl")
    strong = bench.cells_for(data, cells, "strong")
    if len(strong) != 20:
        raise SystemExit(f"goal-v1 strong has {len(strong)} cells, expected 20")
    return strong


def summarize(runs: list[dict], selected: list[dict]) -> dict:
    per: dict = {}
    for row in runs:
        key = (row["id"], row["config"])
        cell = per.setdefault(key, [])
        cell.append(row)
    out: dict = {}
    for cid, guide, threads, tb, reps in CONFIGS:
        config = {"id": cid, "guide": guide, "threads": threads,
                  "tablebases": tb, "repeats": reps, "cells": {}}
        proved = unstable = 0
        for cell in selected:
            rows = per.get((cell["id"], cid), [])
            walls = [r["wall_s"] for r in rows]
            found = [r for r in rows if r["found"]]
            med = round(median(walls), 4) if walls else None
            sp = round(spread(walls), 4) if walls else None
            proved_cell = len(rows) == reps and len(found) == reps
            if proved_cell:
                proved += 1
            is_unstable = bool(proved_cell and sp is not None
                               and sp >= SPREAD_UNSTABLE)
            if is_unstable:
                unstable += 1
            config["cells"][cell["id"]] = {
                "median_wall_s": med,
                "spread": sp,
                "found": len(found),
                "runs": len(rows),
                "status": ("unstable" if is_unstable else
                           "proved" if proved_cell else "failed"),
                "mate": found[-1]["mate"] if found else None,
                "nodes": found[-1]["nodes"] if found else None,
                "walls_s": walls,
            }
        config["proved"] = proved
        config["unstable"] = unstable
        out[cid] = config
    return out


def factor(current: dict, candidate: dict) -> dict:
    common = []
    ratios = []
    for cid, c in current["cells"].items():
        d = candidate["cells"][cid]
        if (c["status"] == "proved" and d["status"] == "proved"):
            common.append(cid)
            ratios.append(d["median_wall_s"] / c["median_wall_s"])
    return {"cells": sorted(common), "n": len(common),
            "geomean": round(geomean(ratios), 6) if ratios else None}


def choose(summary: dict) -> dict:
    """Plan8 step 3, applied verbatim and recorded."""
    ladder = [cid for cid in ("m1t", "m2t", "m4t") if cid in summary]
    max_proved = max(summary[cid]["proved"] for cid in ladder)
    out = {}
    for cid in ladder:
        reasons = []
        if summary[cid]["proved"] < max_proved:
            reasons.append(f"proves {summary[cid]['proved']} < {max_proved} cells")
        if summary[cid]["unstable"] > UNSTABLE_LIMIT:
            reasons.append(f"{summary[cid]['unstable']} unstable > {UNSTABLE_LIMIT}")
        out[cid] = reasons
    eligible = [cid for cid in ladder if not out[cid]]
    if not eligible:
        raise SystemExit("no eligible multi-thread configuration")

    walks = []
    current = eligible[0]
    for cid in eligible[1:]:
        f = factor(summary[current], summary[cid])
        replace = f["geomean"] is not None and f["geomean"] <= 0.9
        walks.append({
            "from": current, "to": cid, "common_cells": f["n"],
            "geomean_to_from": f["geomean"],
            "rule": "replace iff geomean <= 0.9",
            "replace": replace,
        })
        if replace:
            current = cid

    m1 = summary["m1"]
    m1t = summary["m1t"]
    st = factor(m1t, m1)
    single = {
        "reference": "m1t",
        "proposal": None,
        "m1_proved": m1["proved"], "m1t_proved": m1t["proved"],
        "common_cells": st["n"], "geomean_m1_over_m1t": st["geomean"],
        "rule": "m1 replaces m1t as the single-thread reference only if it "
                "proves at least as many cells and is <= 0.95x faster; then "
                "stop, report and propose a new decision entry, never swap "
                "silently",
    }
    if (m1["proved"] >= m1t["proved"] and st["geomean"] is not None
            and st["geomean"] <= 0.95):
        single["proposal"] = "m1 as the single-thread reference (new decision)"
        single["applied_here"] = False
    else:
        single["applied_here"] = False

    return {
        "written_at": datetime.now(timezone.utc).isoformat(),
        "rule": "plan8 step 3 (pre-registered); reference-side walls only",
        "grid": {cid: {"proved": summary[cid]["proved"],
                       "unstable": summary[cid]["unstable"],
                       "threads": summary[cid]["threads"],
                       "guide": summary[cid]["guide"],
                       "tablebases": bool(summary[cid]["tablebases"])}
                 for cid in summary},
        "multi_thread": {
            "excluded": out,
            "eligible": eligible,
            "walk": walks,
            "chosen": current,
            "threads": summary[current]["threads"],
        },
        "single_thread": single,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--resume", action="store_true")
    args = parser.parse_args()

    version = subprocess.run([PROVARI, "--version"], capture_output=True,
                             text=True, check=False).stdout.strip()
    if version != "provari 0.5.0, with its network and model built in":
        raise SystemExit(f"reference version {version!r} is not v0.5.0")
    bench.gate(REPO / "bench/corpus.json", bench.CORPUS_SHA256, "corpus-v1")
    bench.gate(REPO / "bench/high200.jsonl", bench.HIGH200_SHA256, "high200")
    bench.gate(Path(TABLEBASES) / "3-4-5.atbw.md5",
               bench.TB_MANIFEST_SHA256, "tablebase manifest")

    selected = cells()
    runs_path = HERE / "grid-runs.json"
    runs: list[dict] = json.loads(runs_path.read_text()) if (
        args.resume and runs_path.is_file()) else []
    done = {(r["id"], r["config"], r["repeat"]) for r in runs}

    max_repeats = max(c[4] for c in CONFIGS)
    for cell in selected:
        for repeat in range(1, max_repeats + 1):
            for cid, guide, threads, tb, reps in CONFIGS:
                if repeat > reps:
                    continue
                if (cell["id"], cid, repeat) in done:
                    continue
                cmd = command(cell["fen"], guide, threads, tb)
                row = run(cmd)
                row.update({"id": cell["id"], "config": cid, "repeat": repeat,
                            "threads": threads, "guide": guide,
                            "tablebases": tb, "command": cmd})
                runs.append(row)
                runs_path.write_text(json.dumps(runs, indent=2) + "\n")
                print(f"{cell['id']} {cid} {repeat}/{reps} "
                      f"{row['wall_s']:.3f}s found={row['found']}", flush=True)

    summary = summarize(runs, selected)
    grid = {
        "date": datetime.now(timezone.utc).isoformat(),
        "set": str(SET),
        "set_sha256": sha256(SET),
        "cap_s": SECONDS, "memory_mb": MEMORY, "seed": SEED,
        "configs": [{"id": cid, "guide": g, "threads": t,
                     "tablebases": tb, "repeats": r}
                    for cid, g, t, tb, r in CONFIGS],
        "summary": summary,
    }
    (HERE / "grid.json").write_text(json.dumps(grid, indent=2) + "\n")
    choice = choose(summary)
    (HERE / "choice.json").write_text(json.dumps(choice, indent=2) + "\n")
    print(json.dumps({"proved": {k: v["proved"] for k, v in summary.items()},
                      "unstable": {k: v["unstable"] for k, v in summary.items()},
                      "choice": choice["multi_thread"]}, indent=2))


if __name__ == "__main__":
    main()
