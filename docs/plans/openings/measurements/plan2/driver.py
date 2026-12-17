"""One-off evidence driver for openings plan 2 (PD22: no existing tool sends
signals, parses a progress series while a run is live, or reads a live db).

It runs one process at a time: a bounded nf3-d6 search interrupted by SIGINT
at defaults and by SIGTERM at --threads 1, with live `db stats` during each
run and post-stop verify/stats; then a fresh-db search killed with SIGKILL,
verified and followed by a short run that opens, appends and verifies. It
records parsed progress series, final JSON, database stats/verify and checks,
and deletes every scratch database after recording. It books no row and
claims no win; the scratch directory is never committed.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
sys.path.insert(0, str(REPO / "bench"))
import runs  # noqa: E402
from run_bench import last_json  # noqa: E402

DEFAULT_BIN = str(REPO / "target/release/470MI")
NF3_D6 = "rnbqkbnr/ppp1pppp/3p4/8/8/5N2/PPPPPPPP/RNBQKB1R w KQkq - 0 2"
PROGRESS_RE = re.compile(
    r"^(?P<elapsed>[0-9]+(?:\.[0-9]+)?)s info prove: "
    r"(?P<nodes>[0-9]+(?:\.[0-9]+)?[kM]?) nodes "
    r"(?P<rate>[0-9]+(?:\.[0-9]+)?[kM]?)/s "
    r"root (?:(?P<p>[0-9]+)/(?P<d>[0-9]+)|-) "
    r"table (?P<table>[0-9]+)% proofs (?P<proofs>[0-9]+)% "
    r"evals (?P<evals>[0-9]+(?:\.[0-9]+)?[kM]?) "
    r"expansions (?P<exp>[0-9]+(?:\.[0-9]+)?[kM]?) "
    r"db (?:(?:-)|facts_added (?P<facts>[0-9]+(?:\.[0-9]+)?[kM]?) "
    r"entries (?P<entries>[0-9]+(?:\.[0-9]+)?[kM]?) "
    r"bytes (?P<bytes>[0-9]+(?:\.[0-9]+)?[kM]?))"
    r"(?: iteration (?P<iteration>[0-9]+))?"
    r"(?P<full> proofs full)?"
    r"(?: stop (?P<stop>[a-z ]+))?$"
)


def compact(text: str | None) -> float | None:
    if text is None or text == "-":
        return None
    if text.endswith("M"):
        return float(text[:-1]) * 1_000_000.0
    if text.endswith("k"):
        return float(text[:-1]) * 1_000.0
    return float(text)


def parse_progress(line: str) -> dict | None:
    match = PROGRESS_RE.match(line.strip())
    if not match:
        return None
    root = None
    if match.group("p") is not None:
        root = [int(match.group("p")), int(match.group("d"))]
    marks = None
    if match.group("facts") is not None:
        marks = {
            "facts_added": int(round(compact(match.group("facts")))),
            "entries": int(round(compact(match.group("entries")))),
            "bytes": int(round(compact(match.group("bytes")))),
        }
    return {
        "elapsed_s": float(match.group("elapsed")),
        "nodes": int(round(compact(match.group("nodes")))),
        "rate": int(round(compact(match.group("rate")))),
        "root": root,
        "table_fill": int(match.group("table")) / 100.0,
        "proofs_fill": int(match.group("proofs")) / 100.0,
        "evals": int(round(compact(match.group("evals")))),
        "expansions": int(round(compact(match.group("exp")))),
        "db": marks,
        "iteration": (int(match.group("iteration"))
                      if match.group("iteration") is not None else None),
        "proofs_full": bool(match.group("full")),
        "stop": match.group("stop"),
    }


def db_command(binary: str, sub: str, path: Path) -> dict:
    done = subprocess.run([binary, "db", sub, str(path), "--json"],
                          capture_output=True, text=True, check=False)
    return {
        "exit": done.returncode,
        "row": last_json(done.stdout),
        "stderr": done.stderr.strip()[-500:] or None,
    }


def start_proc(binary: str, args: list[str]) -> tuple[subprocess.Popen, list, list, threading.Thread]:
    proc = subprocess.Popen([binary, *args], stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, text=True, errors="replace",
                            bufsize=1)
    series: list[dict] = []
    other: list[str] = []

    def reader() -> None:
        assert proc.stderr is not None
        for raw in proc.stderr:
            line = raw.rstrip("\n")
            sample = parse_progress(line)
            if sample is not None:
                series.append(sample)
            elif line.strip():
                other.append(line)

    thread = threading.Thread(target=reader, daemon=True)
    thread.start()
    return proc, series, other, thread


def wait_for_progress(proc: subprocess.Popen, series: list, db: Path,
                      min_elapsed: float, timeout: float) -> bool:
    started = time.monotonic()
    while time.monotonic() - started < timeout:
        if proc.poll() is not None:
            return False
        # Wait for a parsed line with committed DB bytes and enough elapsed.
        with_db = [s for s in series
                   if s["db"] is not None and s["db"]["bytes"] > 0
                   and s["elapsed_s"] >= min_elapsed]
        if db.is_file() and with_db:
            return True
        time.sleep(0.05)
    return False


def finish_proc(proc: subprocess.Popen, series: list, other: list,
                thread: threading.Thread, timeout: float = 20.0) -> tuple[int | None, str]:
    try:
        proc.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.wait()
        raise SystemExit("driver: process did not stop within timeout")
    thread.join(timeout=2.0)
    stdout = proc.stdout.read() if proc.stdout is not None else ""
    return proc.returncode, stdout


def interrupt_case(binary: str, work: Path, name: str, signal_name: str,
                   threads: int | None, seconds: float,
                   wait_s: float, progress_s: float) -> dict:
    db = work / f"{name}.proofdb"
    proof = work / f"{name}.pvr"
    for path in (db, proof):
        if path.exists():
            path.unlink()
    args = ["prove", NF3_D6, "--seconds", str(seconds), "--memory", "192",
            "--progress-seconds", str(progress_s), "--db", str(db),
            "--proofs", str(proof), "--json"]
    if threads is not None:
        args += ["--threads", str(threads)]
    proc, series, other, thread = start_proc(binary, args)
    ready = wait_for_progress(proc, series, db, wait_s, 20.0)
    if not ready:
        proc.kill()
        finish_proc(proc, series, other, thread, 5.0)
        raise SystemExit(f"driver: {name}: search did not reach live condition")
    live = db_command(binary, "stats", db)
    os.kill(proc.pid, getattr(signal, signal_name))
    returncode, stdout = finish_proc(proc, series, other, thread)
    final = last_json(stdout)
    post_stats = db_command(binary, "stats", db)
    post_verify = db_command(binary, "verify", db)
    proof_exists = proof.exists()
    if proof_exists:
        proof.unlink()
    if db.exists():
        db.unlink()
    errors: list[str] = []
    if returncode != 0:
        errors.append(f"exit {returncode}")
    if final.get("stop") != "interrupted":
        errors.append(f"stop {final.get('stop')}")
    if final.get("interrupted") is not True:
        errors.append("interrupted flag false")
    if final.get("found") is not False:
        errors.append("found true without win")
    if proof_exists:
        errors.append("proof written without win")
    if live["exit"] != 0 or live["row"].get("health", {}).get("status") != "ok":
        errors.append("live db stats failed")
    if post_stats["exit"] != 0 or post_stats["row"].get("health", {}).get("status") != "ok":
        errors.append("post db stats failed")
    if post_verify["exit"] != 0 or post_verify["row"].get("ok") is not True:
        errors.append("post db verify failed")
    if post_verify["row"].get("ignored_tail_bytes") != 0:
        errors.append("post verify ignored tail")
    if post_stats["row"].get("entries") != final.get("db", {}).get("entries"):
        errors.append("post entries != final db entries")
    if post_stats["row"].get("records") != final.get("db", {}).get("entries_added"):
        errors.append("post records != final db entries_added")
    if post_stats["row"].get("bytes") != final.get("db", {}).get("bytes"):
        errors.append("post bytes != final db bytes")
    if not any(s["stop"] == "interrupted" for s in series):
        errors.append("no final interrupted progress line")
    if not any(s["db"] is not None and s["db"]["entries"] > 0 for s in series[:-1]):
        errors.append("no live progress line with DB counters")
    result = {
        "name": name,
        "signal": signal_name,
        "threads_arg": threads,
        "argv": [binary, *args],
        "wall_s": round(sum(s["elapsed_s"] for s in series[-1:]), 3)
                  if series else None,
        "returncode": returncode,
        "interrupted_series": series,
        "final_json": final,
        "proof_exists": proof_exists,
        "live_stats": live,
        "post_stats": post_stats,
        "post_verify": post_verify,
        "log_tail": other[-5:],
        "errors": errors,
    }
    (HERE / f"{name}.json").write_text(json.dumps(result, indent=2) + "\n")
    return result


def kill_case(binary: str, work: Path, seconds: float,
              progress_s: float, follow_seconds: float) -> dict:
    db = work / "kill.proofdb"
    proof = work / "kill.pvr"
    for path in (db, proof):
        if path.exists():
            path.unlink()
    args = ["prove", NF3_D6, "--seconds", str(seconds), "--memory", "192",
            "--threads", "1", "--progress-seconds", str(progress_s),
            "--db", str(db), "--proofs", str(proof), "--json"]
    proc, series, other, thread = start_proc(binary, args)
    ready = wait_for_progress(proc, series, db, 1.0, 20.0)
    if not ready:
        proc.kill()
        finish_proc(proc, series, other, thread, 5.0)
        raise SystemExit("driver: kill case did not reach live condition")
    before = db_command(binary, "stats", db)
    _ = proc.kill()  # SIGKILL on Unix
    _ = proc.wait()
    thread.join(timeout=2.0)
    _ = proc.stdout.read() if proc.stdout is not None else ""
    verify_killed = db_command(binary, "verify", db)
    stats_killed = db_command(binary, "stats", db)
    # A following short run opens, appends and verifies.
    follow_args = ["prove", NF3_D6, "--seconds", str(follow_seconds),
                   "--memory", "192", "--threads", "1", "--progress-seconds",
                   "1", "--db", str(db), "--json"]
    follow = subprocess.run([binary, *follow_args], capture_output=True,
                            text=True, check=False)
    follow_json = last_json(follow.stdout)
    verify_after = db_command(binary, "verify", db)
    stats_after = db_command(binary, "stats", db)
    proof_exists = proof.exists()
    if proof_exists:
        proof.unlink()
    if db.exists():
        db.unlink()
    errors: list[str] = []
    if proc.returncode == 0:
        errors.append("kill exited 0")
    if verify_killed["exit"] != 0 or verify_killed["row"].get("ok") is not True:
        errors.append("db verify after kill failed")
    if stats_killed["exit"] != 0 or stats_killed["row"].get("health", {}).get("status") != "ok":
        errors.append("db stats after kill failed")
    if follow.returncode != 0:
        errors.append(f"follow-up exit {follow.returncode}")
    if follow_json.get("found") is not False:
        errors.append("follow-up found unexpected")
    if verify_after["exit"] != 0 or verify_after["row"].get("ok") is not True:
        errors.append("db verify after follow-up failed")
    if verify_after["row"].get("ignored_tail_bytes") != 0:
        errors.append("follow-up left ignored tail")
    if proof_exists:
        errors.append("proof written without win")
    result = {
        "name": "kill-recovery",
        "argv": [binary, *args],
        "returncode": proc.returncode,
        "series": series,
        "stats_before_kill": before,
        "stats_after_kill": stats_killed,
        "verify_after_kill": verify_killed,
        "follow_up": {
            "argv": [binary, *follow_args],
            "returncode": follow.returncode,
            "final_json": follow_json,
            "stderr": follow.stderr.strip()[-500:] or None,
        },
        "stats_after_follow_up": stats_after,
        "verify_after_follow_up": verify_after,
        "proof_exists": proof_exists,
        "log_tail": other[-5:],
        "errors": errors,
    }
    (HERE / "kill-recovery.json").write_text(json.dumps(result, indent=2) + "\n")
    return result


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", default=DEFAULT_BIN)
    parser.add_argument("--work-dir", default="/tmp/470m1-plan2-driver")
    args = parser.parse_args()
    work = Path(args.work_dir)
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    cases = [
        interrupt_case(args.binary, work, "interrupt-sigint-defaults", "SIGINT",
                       None, 60, 2.0, 0.5),
        interrupt_case(args.binary, work, "interrupt-sigterm-one-thread", "SIGTERM",
                       1, 60, 1.5, 0.25),
        kill_case(args.binary, work, 60, 0.25, 1.0),
    ]
    checks = {
        "binary": args.binary,
        "cases": {case["name"]: {"errors": case["errors"],
                                 "pass": not case["errors"]}
                  for case in cases},
        "pass": all(not case["errors"] for case in cases),
    }
    (HERE / "checks.json").write_text(json.dumps(checks, indent=2) + "\n")
    print(json.dumps(checks, indent=2))
    shutil.rmtree(work, ignore_errors=True)
    return 0 if checks["pass"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
