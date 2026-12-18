"""One-off evidence driver for openings plan 3 (PD22: no existing tool covers
checkpoint cost, torn-generation recovery, crash-during-write or chained warm
segments).

Runs one process at a time and records parsed JSON only; scratch checkpoints,
databases, proofs and temporary directories live outside the repository and
are deleted after recording. It books no row and claims no win.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
sys.path.insert(0, str(REPO / "bench"))
from run_bench import last_json, sha256  # noqa: E402

NF3_D6 = "rnbqkbnr/ppp1pppp/3p4/8/8/5N2/PPPPPPPP/RNBQKB1R w KQkq - 0 2"
CORE = "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1"
DB6 = "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1"
MATE1 = "6rk/8/8/8/8/8/8/6QK w - - 0 1"
MATE1B = "6rk/8/8/8/8/8/8/5Q1K w - - 0 1"
SCRATCH = Path("/workspace/plan3-scratch")
KEYS = ("found", "mate", "nodes", "child_evals", "expansions", "root",
        "stop", "memo_hits", "memo_lookups")


def run(binary: str, args: list[str], timeout: float = 180.0) -> dict:
    done = subprocess.run([binary, *args], capture_output=True, text=True,
                          timeout=timeout, check=False)
    row = last_json(done.stdout)
    return {
        "argv": [binary, *args],
        "exit": done.returncode,
        "json": row,
        "stderr_tail": done.stderr.strip().splitlines()[-3:] if done.stderr.strip() else [],
    }


def plan_split(memory_mb: int, needed_mb: int) -> dict:
    most = (2**63 - 1) >> 20
    t = (memory_mb * 2) // 3
    table = 0 if t == 0 else min(1 << (t.bit_length() - 1), most)
    proofs = min(min(needed_mb, memory_mb - memory_mb // 4), most)
    proofs = max(proofs, memory_mb - table)
    proofs = min(proofs, most)
    table = min(memory_mb - proofs, most)
    memo = 1 if proofs > needed_mb else 0
    return {"table_mb": table, "proofs_mb": proofs - memo, "memo_mb": memo}


def cost(binary: str) -> dict:
    cases = {}
    for memory_mb in (1024, 4096):
        runs = []
        for repeat in range(2):
            path = SCRATCH / f"cost-{memory_mb}-{repeat}.bin"
            for p in (path, Path(str(path) + ".prev")):
                if p.exists():
                    p.unlink()
            done = run(binary, [
                "prove", NF3_D6, "--threads", "1", "--memory", str(memory_mb),
                "--seconds", "1", "--json", "--checkpoint", str(path),
                "--checkpoint-seconds", "0.001",
            ], timeout=300)
            row = done["json"]
            cp = row.get("checkpoint", {})
            runs.append({
                "repeat": repeat,
                "exit": done["exit"],
                "stop": row.get("stop"),
                "nodes": row.get("nodes"),
                "found": row.get("found"),
                "snapshot_bytes": cp.get("bytes"),
                "write_ms": cp.get("last_write_ms"),
                "writes": cp.get("writes"),
                "generation": cp.get("generation"),
                "result_ms": row.get("ms"),
                "memo_mb": row.get("memo_mb"),
                "checkpoint_seconds": row.get("config", {}).get("checkpoint_seconds"),
            })
            for p in (path, Path(str(path) + ".prev")):
                if p.exists():
                    p.unlink()
        cases[str(memory_mb)] = {
            "memory_mb": memory_mb,
            "needed_mb": 2,
            "split": plan_split(memory_mb, 2),
            "runs": runs,
            "max_write_ms": max(r["write_ms"] for r in runs),
            "default_interval_s": 300.0,
            "stall_fraction_at_300s": max(r["write_ms"] for r in runs) / 300_000.0,
        }
    return {"cases": cases, "pass": all(
        r["exit"] == 0 and r["stop"] == "deadline" and r["writes"] == 1
        and r["snapshot_bytes"] > 0 and r["write_ms"] > 0
        for c in cases.values() for r in c["runs"])}


def identity(binary: str) -> dict:
    base_args = ["prove", CORE, "--guide", "hand", "--threads", "1",
                 "--memory", "8", "--seconds", "30", "--json"]
    proof_base = SCRATCH / "id-base.pvr"
    proof_cp = SCRATCH / "id-cp.pvr"
    cp = SCRATCH / "id.bin"
    for p in (proof_base, proof_cp, cp, Path(str(cp) + ".prev")):
        if p.exists():
            p.unlink()
    base = run(binary, base_args + ["--proofs", str(proof_base)])
    cp_run = run(binary, base_args + [
        "--proofs", str(proof_cp), "--checkpoint", str(cp),
        "--checkpoint-seconds", "0.05",
    ])
    base_row = base["json"]
    cp_row = cp_run["json"]
    same_cp = all(base_row.get(k) == cp_row.get(k) for k in KEYS)
    proof_same = sha256(proof_base) == sha256(proof_cp)

    # Stop after the first checkpoint, then resume to completion.
    first_cp = SCRATCH / "id-stop.bin"
    for p in (first_cp, Path(str(first_cp) + ".prev")):
        if p.exists():
            p.unlink()
    proc = subprocess.Popen(
        [binary, *base_args, "--checkpoint", str(first_cp),
         "--checkpoint-seconds", "0.05"],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    started = time.monotonic()
    while not first_cp.is_file():
        if proc.poll() is not None:
            raise SystemExit("identity: process finished before checkpoint")
        if time.monotonic() - started > 15:
            proc.kill()
            raise SystemExit("identity: checkpoint timeout")
        time.sleep(0.01)
    proc.send_signal(signal.SIGTERM)
    out, err = proc.communicate(timeout=15)
    first = last_json(out)
    resumed_proof = SCRATCH / "id-resumed.pvr"
    resumed = run(binary, base_args + [
        "--proofs", str(resumed_proof), "--resume", str(first_cp),
    ])
    resumed_row = resumed["json"]
    same_resume = all(base_row.get(k) == resumed_row.get(k) for k in KEYS)
    resume_proof_same = sha256(proof_base) == sha256(resumed_proof)

    # A torn tail of a later generation recovers the previous one.
    torn = SCRATCH / "id-torn.bin"
    for p in (torn, Path(str(torn) + ".prev")):
        if p.exists():
            p.unlink()
    torn_run = run(binary, base_args + [
        "--checkpoint", str(torn), "--checkpoint-seconds", "0.05",
    ])
    torn_row = torn_run["json"]
    prev = Path(str(torn) + ".prev")
    before = torn.stat().st_size
    torn.write_bytes(torn.read_bytes()[: before // 2])
    recovered = run(binary, base_args + ["--resume", str(torn)])
    rec_row = recovered["json"]
    same_recovered = all(base_row.get(k) == rec_row.get(k) for k in KEYS)

    # Typed configuration mismatches and corruption.
    rejections = []
    valid_cp = SCRATCH / "id-reject.bin"
    for p in (valid_cp, Path(str(valid_cp) + ".prev")):
        if p.exists():
            p.unlink()
    valid = run(binary, [
        "prove", CORE, "--guide", "hand", "--threads", "1", "--memory", "8",
        "--evals", "100000", "--json", "--checkpoint", str(valid_cp),
        "--checkpoint-seconds", "0.001",
    ])
    valid_bytes = valid_cp.read_bytes()
    cases = [
        ("seed",
         ["prove", CORE, "--guide", "hand", "--threads", "1", "--memory", "8",
          "--evals", "100000", "--json", "--resume", str(valid_cp), "--seed", "7"],
         CORE, "hand", "8", "100000"),
        ("guide", None, CORE, "none", "8", "100000"),
        ("memory", None, CORE, "hand", "16", "100000"),
        ("eval limit", None, CORE, "hand", "8", "200000"),
        ("root position", None, MATE1, "hand", "8", "100000"),
    ]
    for field, fixed, fen, guide, memory, evals in cases:
        args = fixed if fixed is not None else [
            "prove", fen, "--guide", guide, "--threads", "1",
            "--memory", memory, "--evals", evals, "--json",
            "--resume", str(valid_cp),
        ]
        done = run(binary, args)
        rejections.append({
            "field": field, "exit": done["exit"],
            "message": done["stderr_tail"][-1] if done["stderr_tail"] else "",
            "pass": done["exit"] == 2 and ("checkpoint mismatch on " + field) in done["stderr_tail"][-1],
        })
    bad = SCRATCH / "id-bad.bin"
    for label, mutate in [
        ("version", lambda b: b[:8] + (9).to_bytes(2, "little") + b[10:]),
        ("magic", lambda b: bytes([b[0] ^ 1]) + b[1:]),
        ("checksum", lambda b: b[: len(b) // 2] + bytes([b[len(b) // 2] ^ 0x55]) + b[len(b) // 2 + 1:]),
    ]:
        bad.write_bytes(mutate(valid_bytes))
        done = run(binary, [
            "prove", CORE, "--guide", "hand", "--threads", "1", "--memory", "8",
            "--evals", "100000", "--json", "--resume", str(bad),
        ])
        needle = {"version": "version 9", "magic": "bad magic",
                  "checksum": "checksum mismatch"}[label]
        rejections.append({
            "field": label, "exit": done["exit"],
            "message": done["stderr_tail"][-1] if done["stderr_tail"] else "",
            "pass": done["exit"] == 2 and needle in done["stderr_tail"][-1],
        })

    result = {
        "cache": {
            "checkpointed_uninterrupted": {
                "pass": same_cp and proof_same,
                "same_counters": same_cp, "same_proof_bytes": proof_same,
                "generation": cp_row.get("checkpoint", {}).get("generation"),
                "writes": cp_row.get("checkpoint", {}).get("writes"),
                "counter": {k: base_row.get(k) for k in KEYS},
            },
            "stop_and_resume": {
                "pass": (first.get("stop") == "interrupted"
                         and same_resume and resume_proof_same),
                "first_stop": first.get("stop"),
                "first_nodes": first.get("nodes"),
                "first_generation": first.get("checkpoint", {}).get("generation"),
                "same_counters": same_resume,
                "same_proof_bytes": resume_proof_same,
            },
            "torn_tail": {
                "pass": (same_recovered
                         and rec_row.get("checkpoint", {}).get("recovered") is True),
                "recovered": rec_row.get("checkpoint", {}).get("recovered"),
                "recovered_tail_bytes": rec_row.get("checkpoint", {}).get("recovered_tail_bytes"),
                "generation": rec_row.get("checkpoint", {}).get("generation"),
                "same_counters": same_recovered,
                "later_generation": torn_row.get("checkpoint", {}).get("generation"),
            },
            "rejections": rejections,
        },
        "pass": False,
    }
    result["pass"] = (result["cache"]["checkpointed_uninterrupted"]["pass"]
                      and result["cache"]["stop_and_resume"]["pass"]
                      and result["cache"]["torn_tail"]["pass"]
                      and all(r["pass"] for r in rejections))
    for p in (proof_base, proof_cp, cp, Path(str(cp) + ".prev"),
              first_cp, Path(str(first_cp) + ".prev"), resumed_proof,
              torn, Path(str(torn) + ".prev"), valid_cp,
              Path(str(valid_cp) + ".prev"), bad):
        if p.exists():
            p.unlink()
    return result


def crash_during_write(binary: str) -> dict:
    # Seed a valid generation at 256 MB, then start another write to the same
    # path, wait for its temporary file and kill -9 mid-write.
    cp = SCRATCH / "crash.bin"
    for p in (cp, Path(str(cp) + ".prev")):
        if p.exists():
            p.unlink()
    args = ["prove", NF3_D6, "--guide", "hand", "--threads", "1",
            "--memory", "256", "--seconds", "1", "--json",
            "--checkpoint", str(cp), "--checkpoint-seconds", "0.001"]
    seed = run(binary, args)
    before = cp.read_bytes()
    before_sha = hashlib.sha256(before).hexdigest()
    proc = subprocess.Popen([binary, *args], stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, text=True)
    started = time.monotonic()
    caught = False
    while time.monotonic() - started < 20:
        temps = [p for p in SCRATCH.glob(".crash.bin.*.tmp") if p.is_file()]
        if temps:
            caught = True
            proc.kill()
            break
        if proc.poll() is not None:
            break
        time.sleep(0.002)
    proc.communicate(timeout=15)
    after_sha = hashlib.sha256(cp.read_bytes()).hexdigest() if cp.is_file() else None
    for temp in SCRATCH.glob(".crash.bin.*.tmp"):
        temp.unlink()
    resumed = run(binary, [
        "prove", NF3_D6, "--guide", "hand", "--threads", "1",
        "--memory", "256", "--seconds", "0.5",
        "--json", "--resume", str(cp),
    ])
    for p in (cp, Path(str(cp) + ".prev")):
        if p.exists():
            p.unlink()
    return {
        "seed_exit": seed["exit"],
        "caught_temp": caught,
        "earlier_checkpoint_intact": before_sha == after_sha,
        "resume_exit": resumed["exit"],
        "resume_generation": resumed["json"].get("checkpoint", {}).get("generation"),
        "pass": (seed["exit"] == 0 and caught and before_sha == after_sha
                 and resumed["exit"] == 0),
    }


def segments(binary: str) -> dict:
    db = SCRATCH / "segments.proofdb"
    proof = SCRATCH / "segments.pvr"
    if db.exists():
        db.unlink()
    if proof.exists():
        proof.unlink()
    rows = []
    for index in (1, 2):
        done = run(binary, [
            "prove", NF3_D6, "--memory", "4096", "--seconds", "10",
            "--json", "--db", str(db), "--proofs", str(proof),
        ], timeout=180)
        row = done["json"]
        stats = run(binary, ["db", "stats", str(db), "--json"])["json"]
        verify = run(binary, ["db", "verify", str(db), "--json"])["json"]
        rows.append({
            "segment": index,
            "exit": done["exit"],
            "stop": row.get("stop"),
            "found": row.get("found"),
            "nodes": row.get("nodes"),
            "child_evals": row.get("child_evals"),
            "root": row.get("root"),
            "table_fill": row.get("table_fill"),
            "proofs_fill": row.get("proofs_fill"),
            "ms": row.get("ms"),
            "facts_added": row.get("db", {}).get("facts_added"),
            "entries_loaded": row.get("db", {}).get("entries_loaded"),
            "entries_added": row.get("db", {}).get("entries_added"),
            "entries": stats.get("entries"),
            "bytes": stats.get("bytes"),
            "verify_ok": verify.get("ok") is True,
            "ignored_tail_bytes": verify.get("ignored_tail_bytes"),
            "proof_written": proof.exists(),
        })
        if proof.exists():
            proof.unlink()
    pass_ = (
        all(r["exit"] == 0 and r["found"] is False and r["verify_ok"]
            and r["ignored_tail_bytes"] == 0 and not r["proof_written"]
            and (r["facts_added"] or 0) > 0 for r in rows)
        and (rows[1]["entries_loaded"] or 0) > 0
    )
    if db.exists():
        db.unlink()
    return {"schema": "prove --db", "memory_mb": 4096, "seconds": 10,
            "segments": rows, "pass": pass_}


def regression(binary: str, baseline: str) -> dict:
    cells = [
        ("core", CORE, "hand"),
        ("1eb80b92f92c",
         "rnbq1b1r/pp1p1kpp/2p1pp1n/8/3PP1P1/2N2N2/PPP2P1P/R1BQKB1R w KQ - 0 1",
         "hand"),
        ("db6a741c723f", DB6, "hand"),
        ("core-default-model", CORE, None),
    ]
    rows = []
    for cell_id, fen, guide in cells:
        pair = {}
        for side, program in (("baseline", baseline), ("candidate", binary)):
            proof = SCRATCH / f"reg-{cell_id}-{side}.pvr"
            if proof.exists():
                proof.unlink()
            args = ["prove", fen, "--seconds", "10", "--memory", "192",
                    "--threads", "1", "--json", "--proofs", str(proof)]
            if guide:
                args += ["--guide", guide]
            done = run(binary=program, args=args)
            row = done["json"]
            pair[side] = {
                "exit": done["exit"],
                "counter": {k: row.get(k) for k in KEYS},
                "proof_sha256": sha256(proof) if proof.exists() else None,
                "proof_bytes": proof.stat().st_size if proof.exists() else None,
            }
            if proof.exists():
                proof.unlink()
        same = (pair["baseline"]["counter"] == pair["candidate"]["counter"]
                and pair["baseline"]["proof_sha256"]
                == pair["candidate"]["proof_sha256"])
        rows.append({"id": cell_id, "pass": same, **pair})
    return {
        "baseline": baseline, "baseline_sha256": sha256(Path(baseline)),
        "candidate": binary, "candidate_sha256": sha256(Path(binary)),
        "rows": rows, "pass": all(r["pass"] for r in rows),
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--bin", default=str(REPO / "target/release/470MI"))
    parser.add_argument("--baseline", default="/tmp/470MI-plan3-baseline")
    parser.add_argument("--only", nargs="*",
                        choices=["cost", "identity", "crash", "segments", "regression"])
    args = parser.parse_args()
    SCRATCH.mkdir(parents=True, exist_ok=True)
    todo = args.only or ["cost", "identity", "crash", "segments", "regression"]
    mapping = {
        "cost": ("cost.json", lambda: cost(args.bin)),
        "identity": ("identity.json", lambda: identity(args.bin)),
        "crash": ("crash-write.json", lambda: crash_during_write(args.bin)),
        "segments": ("segments.json", lambda: segments(args.bin)),
        "regression": ("regression.json", lambda: regression(args.bin, args.baseline)),
    }
    summary = {}
    ok = True
    for name in todo:
        filename, fn = mapping[name]
        result = fn()
        (HERE / filename).write_text(json.dumps(result, indent=2) + "\n")
        summary[name] = result["pass"]
        ok = ok and result["pass"]
        print(json.dumps({name: result["pass"]}), flush=True)
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
