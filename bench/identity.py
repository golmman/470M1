"""Same-tree checks against a golden file or across repeat runs.

`--expect FILE` reruns every golden search (fixed defaults, `--guide hand`
where the golden says) and compares mate, nodes, child_evals; a `found`
false is *censored*, listed but not a mismatch. `--write FILE` writes the
next golden (version + 1, this binary's sha256) from that run — for a
deliberate tree change. `--repeat CELL...` runs each cell three times with
`-v --proofs`, once plain, and compares every counter and the proof bytes.
Exit 1 on any mismatch.

Blind spots: one thread (`--threads 1`) at defaults only; the golden pins
counters, not wall; a censored search hides a real change behind the cap.
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import runs  # noqa: E402
from run_bench import sha256  # noqa: E402

REPEAT_KEYS = ("found", "mate", "nodes", "child_evals", "expansions",
               "seed", "memo_mb")
EXPECT_KEYS = ("mate", "nodes", "child_evals")


def base_args(guide):
    args = ["--seconds", "10", "--memory", "192", "--threads", "1", "--json"]
    if guide:
        args += ["--guide", guide]
    return args


def expect(binary, golden_path: Path, cpu, write: Path | None):
    golden = json.loads(golden_path.read_text())
    matched, mismatches, censored, rows = 0, [], [], []
    for search in golden["searches"]:
        args = base_args(search.get("guide"))
        got = runs.prove(binary, search["fen"], args, cpu=cpu)
        if not got["found"]:
            censored.append({"column": search["column"], "id": search["id"],
                             "got": {k: got.get(k) for k in EXPECT_KEYS},
                             "want": {k: search[k] for k in EXPECT_KEYS}})
            continue
        match = all(got.get(k) == search[k] for k in EXPECT_KEYS)
        row = {"column": search["column"], "id": search["id"],
               "got": {k: got.get(k) for k in EXPECT_KEYS},
               "want": {k: search[k] for k in EXPECT_KEYS},
               "match": match}
        rows.append(row)
        if match:
            matched += 1
        else:
            mismatches.append(row)
        print(f"expect {search['column']} {search['id']}: {match}",
              flush=True)
    out = {
        "expect": str(golden_path),
        "golden_version": golden.get("version"),
        "binary_sha256": sha256(Path(binary)),
        "total": len(golden["searches"]),
        "matched": matched,
        "mismatches": mismatches,
        "censored": censored,
        "rows": rows,
    }
    if write:
        if censored or not rows:
            print("identity: refusing to write a golden: "
                  f"{len(censored)} censored, {len(rows)} completed "
                  "searches — a golden must never lose searches",
                  file=sys.stderr)
            return out, True
        searches = []
        by_id = {(s["column"], s["id"]): s for s in golden["searches"]}
        for row in rows:
            search = by_id[(row["column"], row["id"])]
            searches.append({**{k: search[k] for k in
                                ("column", "id", "fen", "guide")},
                             **row["got"]})
        new_golden = {
            "version": golden.get("version", 0) + 1,
            "source": f"identity.py --write on {sha256(Path(binary))[:12]}",
            "binary_sha256": sha256(Path(binary)),
            "args": ["--seconds", "10", "--memory", "192", "--threads", "1",
                     "--json"],
            "searches": searches,
        }
        Path(write).write_text(json.dumps(new_golden, indent=2) + "\n")
        out["written"] = str(write)
    return out, bool(mismatches)


def repeat(binary, specs, guide, cpu):
    groups = {}
    failed = False
    for spec in specs:
        for cell in runs.cells(spec):
            args = base_args(guide)
            with tempfile.TemporaryDirectory() as tmp:
                verbose = []
                for i in range(3):
                    proof = Path(tmp) / f"{i}.pvr"
                    verbose.append(runs.prove(
                        binary, cell["fen"],
                        args + ["-v", "--proofs", str(proof)], cpu=cpu))
            plain = runs.prove(binary, cell["fen"], args, cpu=cpu)
            identical = all(
                all(r.get(k) == verbose[0].get(k) for k in REPEAT_KEYS)
                for r in verbose)
            proof_sha = {r.get("proof_sha256") for r in verbose}
            bytes_identical = (len(proof_sha) == 1
                               and None not in proof_sha)
            unmoved = all(plain.get(k) == verbose[0].get(k)
                          for k in REPEAT_KEYS)
            ok = identical and bytes_identical and unmoved
            failed = failed or not ok
            groups[cell["id"]] = {
                "guide": guide or "default",
                "runs": verbose,
                "plain_run": plain,
                "identical": identical,
                "proof_bytes_identical": bytes_identical,
                "logging_and_proofs_do_not_move": unmoved,
            }
            print(f"repeat {cell['id']} guide={guide or 'default'}: "
                  f"identical={identical} bytes={bytes_identical} "
                  f"unmoved={unmoved}", flush=True)
    return {"cells": groups, "binary_sha256": sha256(Path(binary))}, failed


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--bin", required=True)
    parser.add_argument("--expect")
    parser.add_argument("--write")
    parser.add_argument("--repeat", nargs="+")
    parser.add_argument("--guide")
    parser.add_argument("--cpu", default="1", help="taskset CPU list, e.g. 1, 0-3, 0,2")
    parser.add_argument("--out")
    args = parser.parse_args(argv)
    if not args.expect and not args.repeat:
        parser.error("needs --expect or --repeat")

    failed = False
    out = {}
    if args.expect:
        result, failed = expect(args.bin, Path(args.expect), args.cpu,
                                Path(args.write) if args.write else None)
        out["expect"] = result
    if args.repeat:
        result, rep_failed = repeat(args.bin, args.repeat, args.guide,
                                    args.cpu)
        out["repeat"] = result
        failed = failed or rep_failed
    if args.out:
        Path(args.out).write_text(json.dumps(out, indent=2) + "\n")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
