#!/usr/bin/env python3
"""Plan 4 gate 4 instruments: cachegrind `Ir`, deep-win walls and startup.

`Ir` is valgrind cachegrind with `--cache-sim=no`, one run per binary, cell
and log level, no `--seconds` so the whole search is counted. `core` is the
gate (cand `<= +0.5%` of base at the default level); mate-in-1 and the log
levels are diagnostics. Deep-win walls alternate `-q` and the default for
five pairs; startup is the median of 20 interleaved mate-in-1 walls. Raw
cachegrind files stay under /tmp; this writes `cachegrind.json`,
`deep_win.json` and `startup.json` beside itself.
"""
import json
import re
import statistics
import subprocess
import sys
import time
from pathlib import Path

CORE = "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1"
DEEP = "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1"
M1 = "6rk/8/8/8/8/8/8/6QK w - - 0 1"
COUNTERS = ("found", "mate", "nodes", "child_evals", "expansions")
RAW = Path("/tmp/470M1-plan4-cachegrind")
HERE = Path(__file__).resolve().parent


def prove(binary: str, fen: str, level: str | None = None) -> list[str]:
    command = [binary, "prove", fen, "--memory", "192", "--guide", "hand",
               "--seed", "0", "--json"]
    if level:
        command += ["--log", level]
    return command


def last_json(text: str) -> dict:
    for line in reversed(text.splitlines()):
        try:
            return json.loads(line)
        except json.JSONDecodeError:
            continue
    return {}


def cachegrind(side: str, binary: str, cell: str, level: str | None = None) -> dict:
    tag = level or "default"
    out = RAW / f"{side}-{cell}-{tag}.out"
    proc = subprocess.run(
        ["valgrind", "--tool=cachegrind", "--cache-sim=no",
         f"--cachegrind-out-file={out}", *prove(binary, CELLS[cell], level)],
        capture_output=True, text=True, check=True)
    refs = re.search(r"I\s+refs:\s+([\d,]+)", proc.stderr)
    if refs is None:
        sys.exit(f"no I refs for {side} {cell} {tag}:\n{proc.stderr}")
    payload = last_json(proc.stdout)
    return {"side": side, "cell": cell, "level": tag,
            "Ir": int(refs.group(1).replace(",", "")),
            **{key: payload.get(key) for key in COUNTERS}}


CELLS = {"core": CORE, "m1_explosion": M1}


def main() -> None:
    base, cand = sys.argv[1], sys.argv[2]
    RAW.mkdir(parents=True, exist_ok=True)

    runs = [cachegrind(side, binary, cell)
            for cell in CELLS for side, binary in (("base", base), ("cand", cand))]
    levels = [cachegrind("cand", cand, "core", level)
              for level in ("error", "debug")]
    by = {(r["side"], r["cell"], r["level"]): r for r in runs + levels}
    delta = {cell: by[("cand", cell, "default")]["Ir"] / by[("base", cell, "default")]["Ir"] - 1
             for cell in CELLS}
    same = {cell: all(by[("base", cell, "default")][k] == by[("cand", cell, "default")][k]
                      for k in COUNTERS)
            for cell in CELLS}
    (HERE / "cachegrind.json").write_text(json.dumps({
        "runs": runs + levels, "delta": delta, "counters_identical": same,
        "gate_core_le_0.005": delta["core"] <= 0.005,
        "core_level_delta_vs_default": {
            level: by[("cand", "core", level)]["Ir"] / by[("cand", "core", "default")]["Ir"] - 1
            for level in ("error", "debug")}}, indent=2) + "\n")

    walls: dict[str, list[float]] = {"quiet": [], "default": []}
    for _ in range(5):
        for key, level in (("quiet", "error"), ("default", "info")):
            started = time.perf_counter()
            subprocess.run(prove(cand, DEEP, level), capture_output=True, check=True)
            walls[key].append(round(time.perf_counter() - started, 5))
    deep_medians = {key: statistics.median(value) for key, value in walls.items()}
    (HERE / "deep_win.json").write_text(json.dumps({
        "cell": "deep-win", "walls_s": walls, "median_s": deep_medians,
        "ratio_quiet_over_default": deep_medians["quiet"] / deep_medians["default"]},
        indent=2) + "\n")

    walls = {"base": [], "cand": []}
    for _ in range(20):
        for side, binary, level in (("base", base, None), ("cand", cand, "error")):
            started = time.perf_counter()
            subprocess.run(prove(binary, M1, level), capture_output=True, check=True)
            walls[side].append(round(time.perf_counter() - started, 5))
    startup_medians = {side: statistics.median(value) for side, value in walls.items()}
    (HERE / "startup.json").write_text(json.dumps({
        "cell": "m1_explosion", "walls_s": walls, "median_s": startup_medians,
        "ratio": startup_medians["cand"] / startup_medians["base"]}, indent=2) + "\n")

    print(json.dumps({"delta": delta, "counters_identical": same,
                      "core_level_delta_vs_default": {
                          level: by[("cand", "core", level)]["Ir"] /
                                 by[("cand", "core", "default")]["Ir"] - 1
                          for level in ("error", "debug")},
                      "deep_win_ratio": deep_medians["quiet"] / deep_medians["default"],
                      "startup_median_s": startup_medians},
                     indent=2))


if __name__ == "__main__":
    main()
