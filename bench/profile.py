"""Cost by source-file area: sampled profiles and exact instruction counts.

Modes (one process at a time, as every bench tool):

- `record`: each run is `perf record -e cpu-clock -F FREQ -- taskset -c CPU
  BIN prove FEN ARGS` (perf itself unpinned). Every sample's period (ns of
  CPU time) is summed by (dso, file offset). Kernel addresses (top bit set)
  are `kernel`; libc, the loader, libgcc and the vdso are `libc/alloc`;
  offsets in the side's binary go through the ELF load segments to an
  address, then `llvm-addr2line --output-style=JSON -f -i -C` to the
  innermost inlined frame whose file is outside Rust's `library/`, and
  that file to an area by the side's map (`MAPS`, first match wins). A
  chain entirely inside `library/` is `libc/alloc` when it touches the
  allocator, else `other` labelled `std:FILE`; a frame without a file is
  `other` labelled `sym:FUNCTION`. Each run also keeps the top
  `--functions` functions and every chosen file, by area. Repeats are
  interleaved (side order reversed on odd repeats); after `--repeats`,
  cells whose total samples on either side are under `--min-samples`
  repeat up to `--max-repeats` (the loop runs at least `--repeats`
  rounds even when that exceeds `--max-repeats`).
- `callgrind`: each run under `valgrind --tool=callgrind --dump-instr=yes`;
  self `Ir` per instruction address (call-cost lines skipped), the
  binary's addresses de-biased by the mode of (first executed address -
  `nm` address) over its functions, then resolved and mapped as above.
  `--cpu` may list several CPUs: one run per CPU at a time (counts are
  exact, so the runs may overlap).
- `report`: from a `record` file of the cells, a `record` file of the
  fixed cell (`--fixed`) and the session's plain row (`--row`), per side
  and cell: plain search time = median plain wall - F, F the side's median
  plain wall on the fixed cell; each run's area time scaled by plain
  median `ms` / the run's `ms` (perf's dilation), minus the fixed cell's
  mean area time (unscaled: its `ms` is under the timer's
  resolution), over the plain median nodes, in
  us/node; `unsampled` is plain search us/node minus the areas' sum. Per
  area: ours - provari (`cand` - `ref`) per cell, its mean, the number of
  cells of the mean's sign, and the larger side's mean per-repeat range.

Record and callgrind sides are `--side NAME BIN MAP` (MAP `ours` or
`provari`); `report` needs the names `ref` and `cand`, as in the row. A
side naming no `--threads` gets `--threads 1`, as `ab.py`.

Blind spots: cpu-clock sampling without a PMU (no cycles or IPC); one
attribution per sample, to the innermost non-`library/` inlined frame, so
a `library/` function the compiler did not inline is `std` or `libc/alloc`
rather than its caller's area; the kernel is one area (kernel symbols are
hidden in this VM); C code (zstd) has no line tables and shows as
`sym:`; the fixed cell's own 161 nodes are counted as fixed cost;
callgrind counts instructions, not time; `callgrind` runs need a longer
`--seconds`, which changes both programs' memory split and so the tree:
its counts are per-node diagnostics unless the run's nodes equal the
plain run's.
"""

from __future__ import annotations

import argparse
import json
import re
import shlex
import shutil
import statistics
import subprocess
import sys
import time
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import runs  # noqa: E402
from ab import full_args  # noqa: E402
from run_bench import last_json, sha256  # noqa: E402

AREAS = ("rules", "guide", "search", "table", "proofs", "tablebases",
         "libc/alloc", "kernel", "other")

# The plan's map, committed before any difference was computed. Patterns
# are searched in the frame's full path; first match wins.
MAPS = {
    "ours": [
        ("rules", [r"/atomic-movegen-[0-9][^/]*/",
                   r"crates/atomic-470m1/src/moves/",
                   r"crates/atomic-470m1/src/(board|types)\.rs$"]),
        ("guide", [r"crates/atomic-470m1/src/guide/"]),
        ("search", [r"crates/atomic-470m1/src/dfpn/",
                    r"crates/atomic-470m1/src/clock\.rs$"]),
        ("table", [r"crates/atomic-470m1/src/table/"]),
        ("proofs", [r"crates/atomic-470m1/src/(proofs|format)/",
                    r"crates/atomic-470m1/src/(walk|lines)\.rs$",
                    r"(^|/)src/app/write\.rs$"]),
    ],
    "provari": [
        ("tablebases", [r"/shakmaty-syzygy-[0-9][^/]*/",
                        r"provari/src/tablebase\.rs$"]),
        ("rules", [r"/shakmaty-[0-9][^/]*/",
                   r"provari/src/(board|moves)\.rs$"]),
        ("guide", [r"provari/src/nnue/", r"provari/src/model\.rs$"]),
        ("search", [r"provari/src/dfpn\.rs$", r"provari/src/dfpn/",
                    r"provari/src/(clock|pause)\.rs$"]),
        ("table", [r"provari/src/table\.rs$"]),
        ("proofs", [r"provari/src/(proofs|format|walk|lines)\.rs$"]),
    ],
}
SYSTEM_DSO = re.compile(r"(libc\.so|ld-linux|libgcc_s|libm\.so|\[vdso\])")
ALLOC = re.compile(r"(library/alloc/|library/std/src/alloc|__rust_alloc|"
                   r"__rust_dealloc|__rust_realloc|__rdl_|/compiler_builtins-|"
                   r"^memcpy|^memset|^memmove|^memcmp)")
PERF_LINE = re.compile(
    r"^\s*(\d+)\s+([0-9a-f]+)\s+\((.*?)(?:\+0x([0-9a-f]+))?\)\s*$")


def area_of_file(map_name: str, path: str):
    for area, patterns in MAPS[map_name]:
        if any(re.search(p, path) for p in patterns):
            return area
    return None


def short(path: str) -> str:
    """A label for an unmapped file: its last three path components."""
    return "/".join(path.split("/")[-3:])


def classify(map_name: str, frames: list[dict]):
    """(area, label, function) for one address's inline chain, innermost first."""
    for frame in frames:
        name = frame.get("FileName") or ""
        if "/" in name and "/library/" not in name:
            area = area_of_file(map_name, name)
            if area is None and ALLOC.search(name):
                area = "libc/alloc"
            func = frame.get("FunctionName") or "?"
            return (area or "other", None if area else short(name), func)
    funcs = [f.get("FunctionName") or "" for f in frames]
    files = [f.get("FileName") or "" for f in frames]
    func = funcs[0] if funcs else "?"
    if any(ALLOC.search(x) for x in files + funcs if x):
        return ("libc/alloc", None, func)
    lib = next((f for f in files if "/library/" in f), None)
    if lib:
        return ("other", "std:" + lib.split("/library/", 1)[1], func)
    return ("other", "sym:" + (func or "?"), func)


def chosen_file(frames: list[dict]):
    """The innermost frame's file outside `library/`, or None."""
    return next((f["FileName"] for f in frames
                 if "/" in (f.get("FileName") or "")
                 and "/library/" not in f["FileName"]), None)


def segments(binary: Path) -> list[tuple[int, int, int]]:
    """(file offset, vaddr, file size) of every LOAD segment."""
    out = subprocess.run(["readelf", "-lW", str(binary)], capture_output=True,
                         text=True, check=True).stdout
    segs = []
    for line in out.splitlines():
        parts = line.split()
        if parts and parts[0] == "LOAD":
            segs.append((int(parts[1], 16), int(parts[2], 16),
                         int(parts[4], 16)))
    return segs


def offset_to_vaddr(segs, offset: int) -> int:
    for off, vaddr, size in segs:
        if off <= offset < off + size:
            return offset - off + vaddr
    return offset


class Resolver:
    """Address -> (area, label, function) for one binary, cached."""

    def __init__(self, binary: Path, map_name: str):
        self.binary = Path(binary)
        self.map_name = map_name
        self.cache: dict[int, tuple] = {}
        self.files: dict[int, str | None] = {}

    def resolve(self, vaddrs) -> None:
        todo = sorted({a for a in vaddrs if a not in self.cache})
        if not todo:
            return
        tool = shutil.which("llvm-addr2line") or "llvm-addr2line"
        done = subprocess.run(
            [tool, "--output-style=JSON", "-f", "-i", "-C", "-e",
             str(self.binary)],
            input="".join(f"0x{a:x}\n" for a in todo), capture_output=True,
            text=True, check=True)
        lines = [x for x in done.stdout.splitlines() if x.strip()]
        if len(lines) != len(todo):
            raise SystemExit(f"profile: llvm-addr2line gave {len(lines)} "
                             f"answers for {len(todo)} addresses")
        for addr, line in zip(todo, lines):
            frames = json.loads(line).get("Symbol") or []
            self.cache[addr] = classify(self.map_name, frames)
            self.files[addr] = chosen_file(frames)

    def __getitem__(self, vaddr: int):
        return self.cache[vaddr]


def tally(costs, resolver: Resolver, functions: int) -> dict:
    """Sum {(kind, key): cost} into areas, other labels and top functions.

    kind is "kernel", "system", "binary" (key a vaddr) or "dso" (key a name)."""
    resolver.resolve(k for (kind, k) in costs if kind == "binary")
    areas = Counter({a: 0 for a in AREAS})
    other: Counter = Counter()
    funcs: Counter = Counter()
    files: Counter = Counter()
    for (kind, key), cost in costs.items():
        if kind == "kernel":
            areas["kernel"] += cost
        elif kind == "system":
            areas["libc/alloc"] += cost
        elif kind == "dso":
            areas["other"] += cost
            other["dso:" + key] += cost
        else:
            area, label, func = resolver[key]
            areas[area] += cost
            if label:
                other[label] += cost
            funcs[f"{area} | {func}"] += cost
            path = resolver.files.get(key)
            files[f"{area} | {short(path) if path else '-'}"] += cost
    return {"total": sum(areas.values()), "areas": dict(areas),
            "other": dict(other.most_common()),
            "functions": dict(funcs.most_common(functions)),
            "files": dict(files.most_common())}


def perf_costs(data: Path, binary: Path) -> tuple[dict, int]:
    """{(kind, key): ns} and the sample count from one perf.data."""
    out = subprocess.run(["perf", "script", "-i", str(data), "-F",
                          "period,ip,dsoff"], capture_output=True, text=True,
                         check=True).stdout
    real = str(Path(binary).resolve())
    segs = segments(binary)
    costs: Counter = Counter()
    samples = 0
    for line in out.splitlines():
        m = PERF_LINE.match(line)
        if not m:
            continue
        samples += 1
        period, ip, dso, off = int(m[1]), int(m[2], 16), m[3], m[4]
        if ip >> 63 or dso == "[kernel.kallsyms]":
            costs[("kernel", None)] += period
        elif SYSTEM_DSO.search(dso):
            costs[("system", None)] += period
        elif off is not None and Path(dso).resolve().as_posix() == real:
            costs[("binary", offset_to_vaddr(segs, int(off, 16)))] += period
        else:
            costs[("dso", Path(dso).name or dso)] += period
    return dict(costs), samples


def callgrind_costs(path: Path, binary: Path) -> tuple[dict, dict]:
    """{(kind, key): Ir} from a callgrind file and the de-bias evidence."""
    real = str(Path(binary).resolve())
    raw: Counter = Counter()
    first: dict[str, int] = {}
    ob = fn = None
    skip = False
    for line in path.read_text(errors="replace").splitlines():
        if line.startswith("ob="):
            ob = line[3:]
        elif line.startswith("fn="):
            fn = line[3:]
        elif line.startswith("calls="):
            skip = True
        elif line[:2] == "0x":
            parts = line.split()
            if skip:
                skip = False
                continue
            addr, ir = int(parts[0], 16), int(parts[1])
            raw[(ob, addr)] += ir
            if ob and Path(ob).resolve().as_posix() == real and fn:
                first[fn] = min(first.get(fn, addr), addr)
    syms = {}
    nm = subprocess.run(["nm", "--defined-only", str(binary)],
                        capture_output=True, text=True).stdout
    for line in nm.splitlines():
        parts = line.split()
        if len(parts) == 3:
            syms.setdefault(parts[2], int(parts[0], 16))
    deltas = Counter(first[f] - syms[f] for f in first if f in syms)
    bias = deltas.most_common(1)[0][0] if deltas else 0
    costs: Counter = Counter()
    for (obj, addr), ir in raw.items():
        if obj and Path(obj).resolve().as_posix() == real:
            costs[("binary", addr - bias)] += ir
        elif obj and SYSTEM_DSO.search(obj):
            costs[("system", None)] += ir
        else:
            costs[("dso", Path(obj or "?").name)] += ir
    evidence = {"bias": bias, "matched_functions": sum(deltas.values()),
                "bias_votes": deltas.most_common(1)[0][1] if deltas else 0}
    return dict(costs), evidence


def counters(stdout: str) -> dict:
    row = last_json(stdout)
    out = {k: row.get(k) for k in runs.COUNTER_KEYS}
    out["ms"] = row.get("ms")
    out["threads"] = (row.get("config") or {}).get("threads")
    return out


def record_run(side, cell, repeat, args, full, raw: Path, resolvers):
    name, binary, _ = side
    data = raw / f"{name}-{cell['id']}-r{repeat}.data"
    argv = ["perf", "record", "-q", "-e", "cpu-clock", "-F", str(args.freq),
            "-o", str(data), "--", "taskset", "-c", str(args.cpu),
            str(binary), "prove", cell["fen"], *full[name]]
    start = time.monotonic()
    done = subprocess.run(argv, capture_output=True, text=True, check=False)
    wall = time.monotonic() - start
    costs, samples = perf_costs(data, binary)
    if not args.keep:
        data.unlink(missing_ok=True)
    row = {"side": name, "cell": cell["id"], "repeat": repeat,
           "perf_wall_s": wall, "returncode": done.returncode,
           "samples": samples, **counters(done.stdout)}
    row.update(tally(costs, resolvers[name], args.functions))
    return row


def callgrind_run(side, cell, args, full, raw: Path, resolvers, cpu):
    name, binary, _ = side
    out = raw / f"{name}-{cell['id']}.callgrind"
    argv = ["taskset", "-c", str(cpu), "valgrind", "--tool=callgrind",
            "--dump-instr=yes", "--dump-line=no", "--compress-strings=no",
            "--compress-pos=no", "--demangle=no",
            f"--callgrind-out-file={out}", str(binary), "prove", cell["fen"],
            *full[name]]
    done = subprocess.run(argv, capture_output=True, text=True, check=False)
    costs, evidence = callgrind_costs(out, binary)
    if not args.keep:
        out.unlink(missing_ok=True)
    row = {"side": name, "cell": cell["id"], "cpu": cpu,
           "returncode": done.returncode, **evidence, **counters(done.stdout)}
    row.update(tally(costs, resolvers[name], args.functions))
    return row


def collect(args, shared) -> dict:
    sides = [(n, Path(b), m) for n, b, m in args.side]
    for _, _, m in sides:
        if m not in MAPS:
            raise SystemExit(f"profile: map is ours or provari, not {m!r}")
    side_args = {n: shlex.split(a) for n, a in args.side_args}
    full = {n: full_args(shared, side_args.get(n, [])) for n, _, _ in sides}
    cells = [c for spec in args.cells for c in runs.cells(spec)]
    raw = Path(args.raw)
    raw.mkdir(parents=True, exist_ok=True)
    resolvers = {n: Resolver(b, m) for n, b, m in sides}
    rows = []
    if args.mode == "record":
        repeat = 0
        todo = list(cells)
        while todo and repeat < max(args.repeats, args.max_repeats):
            seq = list(reversed(sides)) if repeat % 2 else sides
            for cell in todo:
                for side in seq:
                    row = record_run(side, cell, repeat, args, full, raw,
                                     resolvers)
                    rows.append(row)
                    print(f"r{repeat} {cell['id']} {side[0]} ms={row['ms']} "
                          f"samples={row['samples']} found={row['found']}",
                          flush=True)
            repeat += 1
            if repeat >= args.repeats:
                todo = [c for c in todo if any(
                    sum(r["samples"] for r in rows if r["cell"] == c["id"]
                        and r["side"] == n) < args.min_samples
                    for n, _, _ in sides)]
    else:
        cpus = runs_cpus(args.cpu)
        jobs = [(side, cell) for cell in cells for side in sides]
        with ThreadPoolExecutor(max_workers=len(cpus)) as pool:
            futures = [pool.submit(callgrind_run, side, cell, args, full, raw,
                                   resolvers, cpus[i % len(cpus)])
                       for i, (side, cell) in enumerate(jobs)]
            for future in futures:
                row = future.result()
                rows.append(row)
                print(f"{row['cell']} {row['side']} Ir={row['total']} "
                      f"nodes={row['nodes']} bias={row['bias']}", flush=True)
    return {
        "mode": args.mode,
        "sides": {n: {"bin": str(b), "sha256": sha256(b), "map": m,
                      "args": full[n]} for n, b, m in sides},
        "shared_args": shared, "cpu": args.cpu,
        "freq": args.freq if args.mode == "record" else None,
        "repeats": args.repeats, "min_samples": args.min_samples,
        "max_repeats": args.max_repeats, "maps": MAPS,
        "runs": rows,
    }


def runs_cpus(spec: str) -> list[str]:
    out = []
    for part in str(spec).split(","):
        lo, _, hi = part.partition("-")
        out += [str(c) for c in range(int(lo), int(hi or lo) + 1)]
    return out


def _median_found(rows, side, cell, key):
    vals = [r[key] for r in rows if r["id"] == cell and r["side"] == side
            and r["found"] and r.get(key) is not None]
    return statistics.median(vals) if vals else None


def report(profile: dict, fixed: dict, row_dir: Path, fixed_cell: str) -> dict:
    """us/node per area, side and cell; see the module docstring."""
    plain = json.loads((row_dir / "results.json").read_text())["rows"]
    sides = ("ref", "cand")
    out_cells = {}
    fixed_area = {}
    floor = {}
    for side in sides:
        f_wall = _median_found(plain, side, fixed_cell, "wall_s")
        mine = [r for r in fixed["runs"]
                if r["side"] == side and r["cell"] == fixed_cell]
        fixed_area[side] = {a: statistics.mean(r["areas"][a] for r in mine)
                            / 1e9 for a in AREAS}
        floor[side] = {"F_s": f_wall, "fixed_runs": len(mine),
                       "fixed_sampled_s": sum(fixed_area[side].values())}
    for cell in sorted({r["cell"] for r in profile["runs"]}):
        entry = {}
        for side in sides:
            wall = _median_found(plain, side, cell, "wall_s")
            ms = _median_found(plain, side, cell, "ms")
            nodes = _median_found(plain, side, cell, "nodes")
            search_s = wall - floor[side]["F_s"]
            mine = [r for r in profile["runs"]
                    if r["side"] == side and r["cell"] == cell]
            per_run = []
            for r in mine:
                scale = ms / r["ms"]
                per_run.append({a: (r["areas"][a] * scale / 1e9
                                    - fixed_area[side][a]) / nodes * 1e6
                                for a in AREAS})
            areas = {a: statistics.mean(p[a] for p in per_run) for a in AREAS}
            ranges = {a: max(p[a] for p in per_run) - min(p[a] for p in per_run)
                      for a in AREAS}
            p_wall = search_s / nodes * 1e6
            entry[side] = {
                "plain_wall_s": wall, "plain_ms": ms, "nodes": nodes,
                "search_s": search_s, "P_wall_us": p_wall,
                "P_ms_us": ms / 1e3 / nodes * 1e6,
                "areas_us": areas, "range_us": ranges,
                "unsampled_us": p_wall - sum(areas.values()),
                "repeats": len(per_run),
                "samples": sum(r["samples"] for r in mine),
                "other_share": sum(r["areas"]["other"] for r in mine)
                / sum(r["total"] for r in mine),
                "profiled_ms_ratio": [r["ms"] / ms for r in mine],
                "counters_equal": all(
                    (r["nodes"], r["mate"], r.get("child_evals"))
                    == (nodes, _median_found(plain, side, cell, "mate"),
                        _median_found(plain, side, cell, "child_evals"))
                    for r in mine),
            }
        entry["delta_us"] = {a: entry["cand"]["areas_us"][a]
                             - entry["ref"]["areas_us"][a] for a in AREAS}
        entry["delta_us"]["unsampled"] = (entry["cand"]["unsampled_us"]
                                          - entry["ref"]["unsampled_us"])
        entry["delta_P_wall_us"] = (entry["cand"]["P_wall_us"]
                                    - entry["ref"]["P_wall_us"])
        out_cells[cell] = entry
    summary = {}
    for a in (*AREAS, "unsampled"):
        deltas = [c["delta_us"][a] for c in out_cells.values()]
        mean = statistics.mean(deltas)
        same = sum(1 for d in deltas if d * mean > 0)
        rng = None
        if a != "unsampled":
            rng = max(statistics.mean(c[s]["range_us"][a]
                                      for c in out_cells.values())
                      for s in sides)
        summary[a] = {"mean_delta_us": mean, "same_sign_cells": same,
                      "cells": len(deltas), "noise_range_us": rng,
                      "mean_ref_us": statistics.mean(
                          c["ref"]["areas_us"][a] if a != "unsampled"
                          else c["ref"]["unsampled_us"]
                          for c in out_cells.values()),
                      "mean_cand_us": statistics.mean(
                          c["cand"]["areas_us"][a] if a != "unsampled"
                          else c["cand"]["unsampled_us"]
                          for c in out_cells.values())}
    return {"fixed_cell": fixed_cell, "floor": floor,
            "fixed_area_s": fixed_area, "cells": out_cells, "areas": summary}


def parse(argv):
    argv = list(sys.argv[1:] if argv is None else argv)
    shared = ["--seconds", "10", "--memory", "192", "--json"]
    if "--" in argv:
        cut = argv.index("--")
        shared = argv[cut + 1:]
        argv = argv[:cut]
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("mode", choices=("record", "callgrind", "report"))
    parser.add_argument("--side", nargs=3, action="append", default=[],
                        metavar=("NAME", "BIN", "MAP"))
    parser.add_argument("--side-args", nargs=2, action="append", default=[],
                        metavar=("NAME", "ARGS"))
    parser.add_argument("--cells", nargs="+", default=[])
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--min-samples", type=int, default=0)
    parser.add_argument("--max-repeats", type=int, default=8)
    parser.add_argument("--freq", type=int, default=4000)
    parser.add_argument("--cpu", default="1")
    parser.add_argument("--functions", type=int, default=40)
    parser.add_argument("--raw", default="/var/tmp/470M1-profile")
    parser.add_argument("--keep", action="store_true")
    parser.add_argument("--profile", help="report: the cells' record file")
    parser.add_argument("--fixed", help="report: the fixed cell's record file")
    parser.add_argument("--fixed-cell", default="e026f93c8241")
    parser.add_argument("--row", help="report: the session's plain row dir")
    parser.add_argument("--out")
    args = parser.parse_args(argv)
    if args.mode != "report" and (len(args.side) < 1 or not args.cells):
        parser.error("record and callgrind need --side and --cells")
    if args.mode == "report" and not (args.profile and args.fixed and args.row):
        parser.error("report needs --profile, --fixed and --row")
    return args, shared


def main(argv=None):
    args, shared = parse(argv)
    if args.mode == "report":
        out = report(json.loads(Path(args.profile).read_text()),
                     json.loads(Path(args.fixed).read_text()),
                     Path(args.row), args.fixed_cell)
        for a, s in out["areas"].items():
            print(f"{a:12s} ref {s['mean_ref_us']:8.4f} cand "
                  f"{s['mean_cand_us']:8.4f} delta {s['mean_delta_us']:+.4f} "
                  f"sign {s['same_sign_cells']}/{s['cells']} "
                  f"noise {s['noise_range_us']}")
    else:
        out = collect(args, shared)
    if args.out:
        Path(args.out).write_text(json.dumps(out, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
