"""Warm and cold proof-database workloads with both proof checkers.

Subcommands:
  cold     run a cell set against a fresh empty `--db` path per cell/configuration
  prefill  verify cold databases, union their frames, verify and compact twice
  warm     run cells from fresh copies of a compacted prefill database

Every run is one process at a time.  One-thread runs pin CPU 4; default runs
are unpinned and use all available CPUs.  Each run's effective
`config.threads` is recorded and a mismatch stops the tool.  Found proofs are
checked by `470MI check` and `provari check`; a rejection or disagreement is a
veto.  Results carry descriptive walls and work counters only: no factor,
ratio or geomean field.

Blind spots: wall time on a shared host; the workload files are gated only by
the checker and the source set names; the prefill parser checks the v1 header
and frame boundaries, while `db verify` remains the checksum/record oracle.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import struct
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
sys.path.insert(0, str(HERE))
import runs  # noqa: E402
from run_bench import last_json, sha256  # noqa: E402

sys.dont_write_bytecode = True

MAGIC = b"470M1PDB"
HEADER_LEN = 12
RECORD_LEN = 20
MAX_RECORDS = 1_048_576
MAX_PAYLOAD = 20_971_520
SECONDS = 10
MEMORY = 192
SEED = 0
CPU_ONE = "4"


def fail(message: str):
    raise SystemExit(f"proofdb: {message}")


def available_cpus() -> int:
    try:
        return len(os.sched_getaffinity(0))
    except (AttributeError, OSError):
        return os.cpu_count() or 1


def config_names(text: str) -> list[str]:
    names = [part.strip() for part in text.split(",") if part.strip()]
    if not names:
        fail("--configs needs defaults and/or one-thread")
    for name in names:
        if name not in ("defaults", "one-thread"):
            fail(f"unknown configuration {name!r} (want defaults or one-thread)")
    return names


def config_cpu(name: str, cpu_one: str):
    return cpu_one if name == "one-thread" else None


def expected_threads(name: str) -> int:
    return 1 if name == "one-thread" else available_cpus()


def prove_args(config_name: str, db: Path | None, proofs: Path | None,
               seconds: int, memory: int, seed: int) -> list[str]:
    args = ["--seconds", str(seconds), "--memory", str(memory),
            "--seed", str(seed), "--json"]
    if config_name == "one-thread":
        args += ["--threads", "1"]
    if db is not None:
        args += ["--db", str(db)]
    if proofs is not None:
        args += ["--proofs", str(proofs)]
    return args


def build_argv(binary, fen: str, args: list[str], cpu, which=None) -> list[str]:
    argv = [str(binary), "prove", fen, *args]
    finder = which or shutil.which
    if cpu is not None and finder("taskset"):
        argv = ["taskset", "-c", str(cpu), *argv]
    return argv


def run_prove(binary, fen: str, args: list[str], cpu):
    argv = build_argv(binary, fen, args, cpu)
    before = runs._rusage()
    start = time.monotonic()
    done = subprocess.run(argv, capture_output=True, text=True, check=False)
    wall = time.monotonic() - start
    after = runs._rusage()
    row = last_json(done.stdout)
    out = {key: row.get(key) for key in runs.COUNTER_KEYS}
    out["ms"] = row.get("ms")
    out["threads"] = (row.get("config") or {}).get("threads")
    out["db"] = row.get("db")
    out["wall_s"] = wall
    out["minflt"] = after[0] - before[0]
    out["utime_s"] = after[1] - before[1]
    out["stime_s"] = after[2] - before[2]
    out["returncode"] = done.returncode
    out["pinned"] = cpu is not None and shutil.which("taskset") is not None
    out["cpu"] = cpu
    out["stderr"] = done.stderr.strip()[-2000:] or None
    if "--proofs" in args:
        path = Path(args[args.index("--proofs") + 1])
        if path.is_file():
            out["proof_sha256"] = sha256(path)
    return out


def run_json(binary, argv: list[str], what: str) -> dict:
    done = subprocess.run([str(binary), *argv], capture_output=True,
                          text=True, check=False)
    row = last_json(done.stdout)
    if done.returncode != 0 or not row:
        fail(f"{what} exited {done.returncode}: {done.stderr.strip()}")
    return row


def db_stats(binary, db: Path) -> dict:
    return run_json(binary, ["db", "stats", str(db), "--json"],
                    f"db stats {db}")


def db_verify(binary, db: Path) -> dict:
    row = run_json(binary, ["db", "verify", str(db), "--json"],
                   f"db verify {db}")
    checks = row.get("checks") or {}
    if row.get("ok") is not True or not checks or not all(checks.values()):
        fail(f"db verify {db} failed: {row}")
    if row.get("ignored_tail_bytes") != 0:
        fail(f"db verify {db}: ignored_tail_bytes="
             f"{row.get('ignored_tail_bytes')}")
    return row


def db_compact(binary, db: Path) -> dict:
    row = run_json(binary, ["db", "compact", str(db), "--json"],
                   f"db compact {db}")
    if row.get("compacted") is not True:
        fail(f"db compact {db} did not report compacted: {row}")
    return row


def check_verdict(binary, proof: Path) -> dict:
    done = subprocess.run([str(binary), "check", str(proof)],
                          capture_output=True, text=True, check=False)
    row = last_json(done.stdout + "\n" + done.stderr)
    return {"exit": done.returncode,
            "valid": row.get("valid") if "valid" in row else None,
            "error": done.stderr.strip()[-1000:] or None}


def check_proof(binary, provari, proof: Path) -> dict:
    ours = check_verdict(binary, proof)
    theirs = check_verdict(provari, proof)
    if ours["valid"] is not True or theirs["valid"] is not True:
        fail(f"proof rejected ({proof}): ours={ours} provari={theirs}")
    return {"ours": ours, "provari": theirs}


def settings(cell: dict, fen: str, binary, config_name: str,
             db: Path, proofs: Path, out: Path, cpu: str, seconds: int,
             memory: int, seed: int, kind: str) -> dict:
    for path in (proofs,):
        path.parent.mkdir(parents=True, exist_ok=True)
        if path.exists():
            path.unlink()
    args = prove_args(config_name, db, proofs, seconds, memory, seed)
    row = run_prove(binary, fen, args, config_cpu(config_name, cpu))
    if row["returncode"] != 0:
        fail(f"{kind} {config_name} {cell['id']} exited "
             f"{row['returncode']}: {row['stderr']}")
    want = expected_threads(config_name)
    if row["threads"] != want:
        fail(f"{kind} {config_name} {cell['id']}: effective threads "
             f"{row['threads']} != expected {want}")
    if config_name == "one-thread" and not row["pinned"]:
        fail(f"{kind} one-thread {cell['id']}: run was not pinned to CPU {cpu}")
    out_row = {
        "id": cell["id"],
        "fen": fen,
        "exit": row["returncode"],
        "found": row.get("found"),
        "mate": row.get("mate"),
        "seed": row.get("seed"),
        "memo_mb": row.get("memo_mb"),
        "threads": row.get("threads"),
        "wall_s": round(row["wall_s"], 4),
        "ms": row.get("ms"),
        "nodes": row.get("nodes"),
        "child_evals": row.get("child_evals"),
        "expansions": row.get("expansions"),
        "minflt": row.get("minflt"),
        "utime_s": row.get("utime_s"),
        "stime_s": row.get("stime_s"),
        "pinned": row["pinned"],
        "cpu": row["cpu"],
        "db": row.get("db"),
    }
    if proofs.is_file():
        rel = proofs.relative_to(out)
        out_row["proof"] = str(rel)
        out_row["proof_sha256"] = sha256(proofs)
    return out_row


def cell_list(set_path: str, split: str) -> list[dict]:
    spec = set_path if split == "all" else f"{set_path}:{split}"
    cells = runs.cells(spec)
    if not cells:
        fail(f"set {spec} resolved to no cells")
    return cells


def cold_main(args) -> int:
    names = config_names(args.configs)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    scratch = Path(args.scratch)
    cells = cell_list(args.set, args.split)
    result = {
        "binary": str(args.bin),
        "binary_sha256": sha256(Path(args.bin)),
        "provari": str(args.provari),
        "set": str(args.set),
        "set_sha256": sha256(Path(args.set)),
        "split": args.split,
        "workload": "cold",
        "seconds": args.seconds,
        "memory": args.memory,
        "seed": args.seed,
        "configs": {},
    }
    for name in names:
        result["configs"][name] = {
            "expected_threads": expected_threads(name),
            "cpu": config_cpu(name, args.cpu_one),
            "cells": [],
        }
        rows = result["configs"][name]["cells"]
        for cell in cells:
            cid, fen = cell["id"], cell["fen"]
            db = scratch / "cold" / name / f"{cid}.proofdb"
            db.parent.mkdir(parents=True, exist_ok=True)
            if db.exists():
                db.unlink()
            proofs = out / "proofs" / name / f"{cid}.pvr"
            row = settings(cell, fen, args.bin, name, db,
                           proofs, out, args.cpu_one, args.seconds,
                           args.memory, args.seed, "cold")
            row["db_path"] = str(db)
            row["db_bytes"] = db.stat().st_size if db.is_file() else None
            row["db_sha256"] = sha256(db) if db.is_file() else None
            if db.is_file():
                row["stats"] = db_stats(args.bin, db)
                row["verify"] = db_verify(args.bin, db)
            else:
                row["stats"] = None
                row["verify"] = None
            if row["found"]:
                if not proofs.is_file() or not db.is_file():
                    fail(f"cold {name} {cid}: found without proof or database")
                counters = row["db"] or {}
                if counters.get("entries_added", 0) <= 0:
                    fail(f"cold {name} {cid}: entries_added="
                         f"{counters.get('entries_added')}")
                if counters.get("root_hits") != 0:
                    fail(f"cold {name} {cid}: root_hits="
                         f"{counters.get('root_hits')}")
                if counters.get("entries_used") != 0:
                    fail(f"cold {name} {cid}: entries_used="
                         f"{counters.get('entries_used')}")
                if counters.get("ignored_tail_bytes") != 0:
                    fail(f"cold {name} {cid}: ignored_tail_bytes="
                         f"{counters.get('ignored_tail_bytes')}")
                row["check"] = check_proof(args.bin, args.provari, proofs)
            else:
                row["check"] = None
            rows.append(row)
            print(f"cold {name} {cid}: found={row['found']} "
                  f"wall={row['wall_s']:.3f}s "
                  f"added={(row['db'] or {}).get('entries_added')}",
                  flush=True)
    (out / "results.json").write_text(json.dumps(result, indent=2) + "\n")
    return 0


def parse_store_file(path: Path) -> tuple[bytes, list[bytes]]:
    data = path.read_bytes()
    if len(data) < HEADER_LEN:
        fail(f"{path}: shorter than a proofdb header ({len(data)} bytes); "
             "refusing non-header concatenation input")
    if data[:8] != MAGIC:
        fail(f"{path}: bad proofdb magic; refusing non-header "
             "concatenation input")
    version = struct.unpack("<H", data[8:10])[0]
    reserved = struct.unpack("<H", data[10:12])[0]
    if version != 1 or reserved != 0:
        fail(f"{path}: unsupported header version={version} "
             f"reserved={reserved}; refusing non-header concatenation input")
    frames = []
    offset = HEADER_LEN
    while offset < len(data):
        remain = len(data) - offset
        if remain < 12:
            fail(f"{path}: trailing {remain} bytes after frames; refusing "
                 "to concatenate a partial frame")
        count, payload = struct.unpack("<II", data[offset:offset + 8])
        if (count == 0 or count > MAX_RECORDS or payload > MAX_PAYLOAD
                or payload != count * RECORD_LEN):
            fail(f"{path}: invalid frame header at offset {offset} "
                 f"(count={count} payload={payload})")
        total = 12 + payload
        if remain < total:
            fail(f"{path}: truncated frame at offset {offset}")
        frames.append(data[offset:offset + total])
        offset += total
    return data[:HEADER_LEN], frames


def union_frames(sources: list[tuple[str, Path]], target: Path) -> dict:
    if not sources:
        fail("frame union needs at least one source database")
    ids = [cell_id for cell_id, _ in sources]
    if len(ids) != len(set(ids)):
        fail(f"frame union has duplicate source ids: {ids}")
    ordered = sorted(sources, key=lambda item: item[0])
    target = Path(target)
    resolved = target.resolve()
    if any(Path(path).resolve() == resolved for _, path in ordered):
        fail(f"frame union target {target} is also a source database")
    header = None
    all_frames = []
    records = 0
    for cell_id, path in ordered:
        source_header, frames = parse_store_file(Path(path))
        if header is None:
            header = source_header
        all_frames.extend(frames)
        for frame in frames:
            records += struct.unpack("<I", frame[:4])[0]
    target.parent.mkdir(parents=True, exist_ok=True)
    tmp = target.with_name(target.name + ".tmp")
    tmp.write_bytes(header + b"".join(all_frames))
    os.replace(tmp, target)
    return {
        "order": [cell_id for cell_id, _ in ordered],
        "frames": len(all_frames),
        "records": records,
        "bytes": target.stat().st_size,
        "sha256": sha256(target),
    }


def prefill_sources(args) -> list[tuple[str, Path]]:
    sources = []
    if args.results:
        data = json.loads(Path(args.results).read_text())
        config = (data.get("configs") or {}).get(args.config)
        if config is None:
            fail(f"{args.results}: no configuration {args.config!r}")
        for cell in config.get("cells", []):
            if not cell.get("db_path") or not Path(cell["db_path"]).is_file():
                fail(f"{args.results}: cell {cell.get('id')} has no source "
                     f"database at {cell.get('db_path')!r}")
            sources.append((cell["id"], Path(cell["db_path"])))
    for item in args.source or []:
        if "=" not in item:
            fail(f"--source expects ID=PATH, not {item!r}")
        cell_id, path = item.split("=", 1)
        sources.append((cell_id, Path(path)))
    if not sources:
        fail("prefill needs --results or --source")
    return sources


def prefill_main(args) -> int:
    sources = prefill_sources(args)
    target = Path(args.target)
    source_rows = []
    source_entries_sum = 0
    source_records_sum = 0
    for cell_id, path in sorted(sources, key=lambda item: item[0]):
        verify = db_verify(args.bin, path)
        stats = db_stats(args.bin, path)
        source_entries_sum += stats["entries"]
        source_records_sum += stats["records"]
        source_rows.append({
            "id": cell_id,
            "path": str(path),
            "bytes": path.stat().st_size,
            "sha256": sha256(path),
            "stats": stats,
            "verify": verify,
        })
    union = union_frames(sources, target)
    union_verify = db_verify(args.bin, target)
    union_stats = db_stats(args.bin, target)
    union_bytes = target.stat().st_size
    union_sha = sha256(target)
    if union_stats["records"] != source_records_sum:
        fail(f"union records {union_stats['records']} != source records "
             f"{source_records_sum}")
    if union_stats["entries"] > source_entries_sum:
        fail(f"union entries {union_stats['entries']} > source entries "
             f"{source_entries_sum}")

    first = db_compact(args.bin, target)
    verify_first = db_verify(args.bin, target)
    stats_first = db_stats(args.bin, target)
    bytes_first = target.stat().st_size
    sha_first = sha256(target)
    if first["entries"] != union_stats["entries"]:
        fail(f"compact entries {first['entries']} != union live "
             f"{union_stats['entries']}")
    if first["records_before"] != union_stats["records"]:
        fail(f"compact records_before {first['records_before']} != union "
             f"records {union_stats['records']}")
    if (first["dead_dropped"]
            != first["records_before"] - first["entries"]):
        fail(f"compact dead_dropped does not add up: {first}")

    second = db_compact(args.bin, target)
    verify_second = db_verify(args.bin, target)
    stats_second = db_stats(args.bin, target)
    bytes_second = target.stat().st_size
    sha_second = sha256(target)
    if sha_second != sha_first or bytes_second != bytes_first:
        fail(f"second compact changed bytes: {sha_first} -> {sha_second}")
    if second["entries"] != first["entries"]:
        fail(f"second compact entries {second['entries']} != "
             f"{first['entries']}")
    if stats_second["entries"] != stats_first["entries"]:
        fail("compaction lost live entries")

    result = {
        "binary": str(args.bin),
        "binary_sha256": sha256(Path(args.bin)),
        "target": str(target),
        "sources": source_rows,
        "counts": {
            "source_entries_sum": source_entries_sum,
            "source_records_sum": source_records_sum,
            "union_entries": union_stats["entries"],
            "union_records": union_stats["records"],
            "compact_entries": first["entries"],
        },
        "union": {
            "bytes": union_bytes,
            "sha256": union_sha,
            "order": union["order"],
            "frames": union["frames"],
            "records": union["records"],
            "stats": union_stats,
            "verify": union_verify,
        },
        "compact": {
            "first": first,
            "verify_after_first": verify_first,
            "stats_after_first": stats_first,
            "bytes_after_first": bytes_first,
            "sha256_after_first": sha_first,
            "second": second,
            "verify_after_second": verify_second,
            "stats_after_second": stats_second,
            "bytes_after_second": bytes_second,
            "sha256_after_second": sha_second,
            "byte_identical": sha_second == sha_first,
        },
        "base": {
            "path": str(target),
            "bytes": bytes_second,
            "sha256": sha_second,
        },
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=2) + "\n")
    print(f"prefill {target}: sources={len(source_rows)} "
          f"entries={first['entries']} bytes={bytes_second} "
          f"sha256={sha_second[:12]}", flush=True)
    return 0


def parse_workload(text: str) -> tuple[str, str, str, str]:
    if "=" not in text:
        fail(f"--workload expects LABEL=SET:SPLIT:KIND, not {text!r}")
    label, spec = text.split("=", 1)
    parts = spec.split(":")
    if len(parts) != 3 or parts[2] not in ("search", "root-hit"):
        fail(f"--workload expects LABEL=SET:SPLIT:search|root-hit, not {text!r}")
    return label, parts[0], parts[1], parts[2]


def warm_main(args) -> int:
    names = config_names(args.configs)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    scratch = Path(args.scratch)
    base = Path(args.base)
    if not base.is_file():
        fail(f"warm base database missing: {base}")
    base_sha_before = sha256(base)
    base_bytes = base.stat().st_size
    workloads = []
    seen = set()
    for text in args.workload:
        label, set_path, split, kind = parse_workload(text)
        if label in seen:
            fail(f"duplicate workload label {label!r}")
        seen.add(label)
        workloads.append((label, set_path, split, kind))
    if not workloads:
        fail("warm needs at least one --workload")
    result = {
        "binary": str(args.bin),
        "binary_sha256": sha256(Path(args.bin)),
        "provari": str(args.provari),
        "base": {
            "path": str(base),
            "bytes": base_bytes,
            "sha256_before": base_sha_before,
            "sha256_after": None,
            "unchanged": None,
        },
        "seconds": args.seconds,
        "memory": args.memory,
        "seed": args.seed,
        "configs": {
            name: {
                "expected_threads": expected_threads(name),
                "cpu": config_cpu(name, args.cpu_one),
            }
            for name in names
        },
        "workloads": {},
        "violations": [],
    }
    violations = result["violations"]
    for label, set_path, split, kind in workloads:
        cells = cell_list(set_path, split)
        workload = {
            "set": set_path,
            "set_sha256": sha256(Path(set_path)),
            "split": split,
            "kind": kind,
            "configs": {},
        }
        result["workloads"][label] = workload
        for name in names:
            rows = []
            workload["configs"][name] = {"cells": rows}
            for cell in cells:
                cid, fen = cell["id"], cell["fen"]
                db = scratch / "warm" / label / name / f"{cid}.proofdb"
                db.parent.mkdir(parents=True, exist_ok=True)
                if db.exists():
                    db.unlink()
                shutil.copyfile(base, db)
                copy_sha_before = sha256(db)
                copy_bytes_before = db.stat().st_size
                if copy_sha_before != base_sha_before:
                    fail(f"warm copy {db} differs from base before run")
                proofs = out / "proofs" / label / name / f"{cid}.pvr"
                row = settings(cell, fen, args.bin, name, db,
                               proofs, out, args.cpu_one, args.seconds,
                               args.memory, args.seed, f"warm {label}")
                row["db_sha256_before"] = copy_sha_before
                row["db_bytes_before"] = copy_bytes_before
                row["db_sha256_after"] = sha256(db)
                row["db_bytes_after"] = db.stat().st_size
                row["db_unchanged"] = (row["db_sha256_after"]
                                       == copy_sha_before)
                counters = row["db"] or {}
                if row["found"]:
                    if not proofs.is_file():
                        fail(f"warm {label} {name} {cid}: found without "
                             "exported proof")
                    row["check"] = check_proof(args.bin, args.provari,
                                               proofs)
                else:
                    row["check"] = None
                if kind == "root-hit":
                    why = []
                    if not row["found"]:
                        why.append("not found")
                    if counters.get("root_lookups") != 1:
                        why.append(f"root_lookups={counters.get('root_lookups')}")
                    if counters.get("root_hits") != 1:
                        why.append(f"root_hits={counters.get('root_hits')}")
                    if counters.get("entries_added") != 0:
                        why.append(f"entries_added="
                                   f"{counters.get('entries_added')}")
                    if counters.get("entries_used", 0) < 1:
                        why.append(f"entries_used="
                                   f"{counters.get('entries_used')}")
                    if not row["db_unchanged"]:
                        why.append("copied database changed")
                    row["root_hit_ok"] = not why
                    if why:
                        violations.append(
                            f"root-hit {label} {name} {cid}: "
                            + ", ".join(why))
                rows.append(row)
                print(f"warm {label} {name} {cid}: found={row['found']} "
                      f"wall={row['wall_s']:.3f}s "
                      f"root_hits={counters.get('root_hits')} "
                      f"added={counters.get('entries_added')}",
                      flush=True)
    base_sha_after = sha256(base)
    result["base"]["sha256_after"] = base_sha_after
    result["base"]["unchanged"] = base_sha_after == base_sha_before
    if not result["base"]["unchanged"]:
        fail(f"warm base database changed: {base_sha_before} -> "
             f"{base_sha_after}")
    (out / "results.json").write_text(json.dumps(result, indent=2) + "\n")
    if violations:
        fail(f"{len(violations)} root-hit violation(s): "
             + "; ".join(violations[:5]))
    return 0


def common_workload_args(parser):
    parser.add_argument("--bin", required=True)
    parser.add_argument("--provari", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--scratch", required=True)
    parser.add_argument("--configs", default="defaults,one-thread")
    parser.add_argument("--seconds", type=int, default=SECONDS)
    parser.add_argument("--memory", type=int, default=MEMORY)
    parser.add_argument("--seed", type=int, default=SEED)
    parser.add_argument("--cpu-one", default=CPU_ONE)


def parser():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = p.add_subparsers(dest="command", required=True)
    cold = sub.add_parser("cold")
    common_workload_args(cold)
    cold.add_argument("--set", required=True)
    cold.add_argument("--split", default="strong")
    cold.set_defaults(func=cold_main)
    prefill = sub.add_parser("prefill")
    prefill.add_argument("--bin", required=True)
    prefill.add_argument("--out", required=True)
    prefill.add_argument("--target", required=True)
    prefill.add_argument("--results")
    prefill.add_argument("--config", default="one-thread")
    prefill.add_argument("--source", action="append")
    prefill.set_defaults(func=prefill_main)
    warm = sub.add_parser("warm")
    common_workload_args(warm)
    warm.add_argument("--base", required=True)
    warm.add_argument("--workload", action="append", required=True)
    warm.set_defaults(func=warm_main)
    return p


def main(argv=None):
    args = parser().parse_args(argv)
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
