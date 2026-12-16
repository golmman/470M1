"""Tests for the reusable measurement tools (runs, ab, identity, census,
decompose, divergence, sweep, sweep_score). Stub binaries are small
Python scripts; no oracle, data, network or real 470MI build is needed.

Run by `make test`: `python3 -m unittest discover -s bench -p 'test_*.py'`.
"""

from __future__ import annotations

import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest
from unittest import mock
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import ab  # noqa: E402
import census  # noqa: E402
import decompose  # noqa: E402
import divergence  # noqa: E402
import identity  # noqa: E402
import profile  # noqa: E402
import proofdb  # noqa: E402
import run_bench  # noqa: E402
import runs  # noqa: E402
import stress  # noqa: E402
import sweep  # noqa: E402
import sweep_score  # noqa: E402

PLAN19 = HERE.parent / "docs/plans/guided/measurements/plan19"
PLAN20 = HERE.parent / "docs/plans/guided/measurements/plan20"
TUNE_PLAN1 = HERE.parent / "docs/plans/tune/measurements/plan1"
PAR_PLAN3 = HERE.parent / "docs/plans/parallel/measurements/plan3"

PROVE_STUB = """#!{py}
import json, os, sys
log = os.environ.get("STUB_LOG")
if log:
    with open(log, "a") as fh:
        fh.write(json.dumps(sys.argv[1:]) + "\\n")
if sys.argv[1] == "check":
    valid = not os.environ.get("STUB_INVALID")
    print(json.dumps({"valid": valid}))
    sys.exit(0 if valid else 1)
fen = sys.argv[2]
threads = 4
if "--threads" in sys.argv:
    threads = int(sys.argv[sys.argv.index("--threads") + 1])
row = {"found": True, "mate": 3, "nodes": 10, "child_evals": 20,
       "expansions": 5, "seed": 0, "memo_mb": 1, "ms": 7,
       "config": {"threads": threads}}
if os.environ.get("STUB_NOT_FOUND"):
    row["found"] = False
if "--proofs" in sys.argv:
    open(sys.argv[sys.argv.index("--proofs") + 1], "w").write(
        os.environ.get("STUB_PROOF_BYTES", "proof"))
if os.environ.get("STUB_BAD_COUNTERS"):
    row["nodes"] = 11
if os.environ.get("STUB_EXIT"):
    sys.exit(1)
print("noise")
print(json.dumps(row))
"""

PROOFDB_STUB = """#!{py}
import json, os, sys
log = os.environ.get("STUB_LOG")
if log:
    with open(log, "a") as fh:
        fh.write(json.dumps(sys.argv[1:]) + "\\n")
cmd = sys.argv[1]
if cmd == "check":
    is_prov = "provari" in os.path.basename(sys.argv[0])
    key = "STUB_PROVARI_VALID" if is_prov else "STUB_OURS_VALID"
    valid = os.environ.get(key, "1") == "1"
    print(json.dumps({"valid": valid}))
    sys.exit(0 if valid else 1)
if cmd == "db":
    sub = sys.argv[2]
    if sub == "verify":
        print(json.dumps({"ok": True, "version": 1, "entries": 1,
                          "records": 1, "frames": 1, "bytes": 32,
                          "ignored_tail_bytes": 0,
                          "checks": {"magic": True, "version": True,
                                     "frames": True, "records": True,
                                     "checksums": True}}))
    elif sub == "stats":
        print(json.dumps({"version": 1, "entries": 1, "records": 1,
                          "dead_records": 0, "live_keys": 1, "frames": 1,
                          "bytes": 32,
                          "length": {"min": 0, "max": 3},
                          "limit": {"min": 99, "max": 99, "any": 1},
                          "health": {"status": "ok",
                                     "ignored_tail_bytes": 0}}))
    elif sub == "compact":
        print(json.dumps({"compacted": True, "entries": 1,
                          "records_before": 1, "records_after": 1,
                          "dead_dropped": 0, "bytes_before": 32,
                          "bytes_after": 32}))
    sys.exit(0)
if cmd == "prove":
    fen = sys.argv[2]
    args = sys.argv[3:]
    n = len(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else (os.cpu_count() or 1)
    threads = int(os.environ.get("STUB_DEFAULT_THREADS", str(n)))
    if "--threads" in args:
        threads = int(args[args.index("--threads") + 1])
    if os.environ.get("STUB_THREADS_OVERRIDE"):
        threads = int(os.environ["STUB_THREADS_OVERRIDE"])
    db_path = args[args.index("--db") + 1] if "--db" in args else None
    if "--proofs" in args:
        open(args[args.index("--proofs") + 1], "w").write("proof")
    loaded = bool(db_path) and os.path.isfile(db_path)
    root_hit = int(os.environ.get("STUB_ROOT_HIT", "0") == "1" and loaded)
    added = 0 if root_hit else 2
    if db_path and not loaded:
        open(db_path, "wb").write(b"470M1PDB" + (1).to_bytes(2, "little")
                                  + (0).to_bytes(2, "little"))
    db = {"path": db_path, "entries_loaded": 1 if loaded else 0,
          "entries_added": added, "entries_used": 1 if root_hit else 0,
          "lookups": 1, "hits": int(root_hit),
          "root_lookups": 1, "root_hits": int(root_hit),
          "inner_lookups": 0, "inner_hits": 0,
          "ignored_tail_bytes": 0, "compacted": False}
    row = {"found": True, "mate": 3, "nodes": 10, "child_evals": 20,
           "expansions": 5, "seed": 0, "memo_mb": 1, "ms": 7,
           "config": {"threads": threads, "db": db_path}, "db": db}
    if os.environ.get("STUB_NOT_FOUND"):
        row["found"] = False
    print(json.dumps(row))
    sys.exit(0)
sys.exit(2)
"""

LINE_STUB = """#!{py}
import json, sys
mapping = json.load(open(sys.argv[2]))
key = " ".join(sys.argv[3:])
print(json.dumps(mapping[key]))
"""


def stub(text, directory, name="stub"):
    path = Path(directory) / name
    path.write_text(text.replace("{py}", sys.executable))
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    return str(path)


class RunsTests(unittest.TestCase):
    def test_prove_parses_and_measures(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(PROVE_STUB, tmp)
            proof = Path(tmp) / "x.pvr"
            row = runs.prove(binary, "fen",
                             ["--json", "--proofs", str(proof)])
            self.assertEqual(row["found"], True)
            self.assertEqual(row["mate"], 3)
            self.assertEqual(row["ms"], 7)
            self.assertIn("minflt", row)
            self.assertIn("utime_s", row)
            self.assertIn("stime_s", row)
            self.assertEqual(row["returncode"], 0)
            self.assertEqual(row["pinned"], False)
            import hashlib
            self.assertEqual(row["proof_sha256"],
                             hashlib.sha256(b"proof").hexdigest())

    def test_cells_forms(self):
        self.assertEqual(runs.cells("id=FEN"), [{"id": "id", "fen": "FEN"}])
        core = runs.cells("core")
        self.assertEqual(core[0]["id"], "core")
        by_id = {c["id"]: c for c in runs.cells(
            str(HERE / "sets/guard.json"))}
        self.assertIn("core", by_id)
        strong = runs.cells(str(HERE / "sets/guard.json:strong"))
        self.assertEqual(len(strong), 3)
        uniq = runs.cells("db6a")
        self.assertEqual(uniq[0]["id"], "db6a741c723f")
        with self.assertRaises(SystemExit):
            runs.cells("no-such-cell")
        with self.assertRaises(SystemExit):
            runs.cells("1")  # prefix shared by many ids


class AbTests(unittest.TestCase):
    def test_order_side_args_and_ratios(self):
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "log.jsonl"
            env = dict(os.environ, STUB_LOG=str(log),
                       STUB_NOT_FOUND="1")
            binary = stub(PROVE_STUB, tmp)
            out = Path(tmp) / "ab.json"
            old = os.environ.copy()
            os.environ.update(env)
            try:
                ab.main(["--side", "one", binary, "--side", "two", binary,
                         "--side-args", "two", "--memory 1",
                         "--cells", "x=FEN", "--repeats", "4", "--cpu", "0",
                         "--out", str(out), "--", "--seconds", "1",
                         "--evals", "1", "--json"])
            finally:
                os.environ.clear()
                os.environ.update(old)
            calls = [json.loads(line) for line in log.read_text().splitlines()]
            # r0 one,two; r1 two,one; r2 one,two; r3 two,one
            order = []
            for c in calls:
                order.append("two" if "--memory" in c[4:] else "one")
            self.assertEqual(order, ["one", "two", "two", "one",
                                     "one", "two", "two", "one"])
            data = json.loads(out.read_text())
            cell = data["cells"]["x"]
            self.assertFalse(any(r["found"] for r in data["runs"]))
            self.assertIsNotNone(cell["sides"]["two"]["ratio_to_first"])
            args = data["sides"]["two"]["args"]
            self.assertEqual(args[-2:], ["--threads", "1"])
            self.assertEqual(args[args.index("--memory") + 1], "1")
            for call in calls:
                self.assertEqual(
                    call[call.index("--threads") + 1], "1", call)
            self.assertEqual(cell["sides"]["one"]["failed"], 0)
            self.assertEqual(cell["sides"]["two"]["failed"], 0)

    def test_a_side_naming_threads_keeps_it(self):
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "log.jsonl"
            binary = stub(PROVE_STUB, tmp)
            old = os.environ.copy()
            os.environ["STUB_LOG"] = str(log)
            try:
                ab.main(["--side", "one", binary, "--side", "two", binary,
                         "--side-args", "two", "--threads 2",
                         "--cells", "x=FEN", "--repeats", "1",
                         "--out", str(Path(tmp) / "ab.json")])
            finally:
                os.environ.clear()
                os.environ.update(old)
            calls = [json.loads(line) for line in log.read_text().splitlines()]
            self.assertEqual(calls[0][calls[0].index("--threads") + 1], "1")
            self.assertEqual(calls[1][calls[1].index("--threads") + 1], "2")
            data = json.loads((Path(tmp) / "ab.json").read_text())
            self.assertEqual(data["sides"]["two"]["args"][-2:],
                             ["--threads", "2"])

    def test_failed_runs_are_counted(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(PROVE_STUB, tmp)
            os.environ["STUB_EXIT"] = "1"
            try:
                ab.main(["--side", "one", binary, "--side", "two", binary,
                         "--cells", "x=FEN", "--repeats", "2",
                         "--out", str(Path(tmp) / "ab.json")])
            finally:
                del os.environ["STUB_EXIT"]
            cell = json.loads((Path(tmp) / "ab.json").read_text())[
                "cells"]["x"]
            self.assertEqual(cell["sides"]["one"]["failed"], 2)
            self.assertEqual(cell["sides"]["two"]["failed"], 2)


class IdentityTests(unittest.TestCase):
    def _golden(self, tmp, searches):
        golden = {"version": 1, "searches": searches}
        path = Path(tmp) / "g.json"
        path.write_text(json.dumps(golden))
        return path

    def test_expect_match_and_write(self):
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "log.jsonl"
            binary = stub(PROVE_STUB, tmp)
            golden = self._golden(tmp, [{
                "column": "c", "id": "i", "fen": "F", "guide": None,
                "mate": 3, "nodes": 10, "child_evals": 20}])
            out = Path(tmp) / "out.json"
            new = Path(tmp) / "v2.json"
            old = os.environ.copy()
            os.environ["STUB_LOG"] = str(log)
            try:
                rc = identity.main(["--bin", binary, "--expect", str(golden),
                                    "--write", str(new), "--out", str(out)])
            finally:
                os.environ.clear()
                os.environ.update(old)
            self.assertEqual(rc, 0)
            data = json.loads(out.read_text())["expect"]
            self.assertEqual(data["matched"], 1)
            written = json.loads(new.read_text())
            self.assertEqual(written["version"], 2)
            self.assertIn("--threads", written["args"])
            calls = [json.loads(line)
                     for line in log.read_text().splitlines()]
            for call in calls:
                self.assertEqual(
                    call[call.index("--threads") + 1], "1", call)

    def test_expect_mismatch_and_censored(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(PROVE_STUB, tmp)
            os.environ["STUB_BAD_COUNTERS"] = "1"
            try:
                golden = self._golden(tmp, [
                    {"column": "c", "id": "bad", "fen": "F", "guide": None,
                     "mate": 3, "nodes": 10, "child_evals": 20},
                    {"column": "c", "id": "ok", "fen": "F", "guide": None,
                     "mate": 3, "nodes": 11, "child_evals": 20}])
                rc = identity.main(["--bin", binary, "--expect",
                                    str(golden)])
            finally:
                del os.environ["STUB_BAD_COUNTERS"]
            self.assertEqual(rc, 1)
        # censored: found false is not a mismatch
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(PROVE_STUB, tmp)
            os.environ["STUB_NOT_FOUND"] = "1"
            try:
                golden = self._golden(tmp, [{
                    "column": "c", "id": "i", "fen": "F", "guide": None,
                    "mate": 3, "nodes": 10, "child_evals": 20}])
                out = Path(tmp) / "out.json"
                rc = identity.main(["--bin", binary, "--expect",
                                    str(golden), "--out", str(out)])
            finally:
                del os.environ["STUB_NOT_FOUND"]
            self.assertEqual(rc, 0)
            data = json.loads(out.read_text())["expect"]
            self.assertEqual(len(data["censored"]), 1)
            self.assertEqual(data["matched"], 0)

    def test_write_refuses_a_censored_search(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(PROVE_STUB, tmp)
            os.environ["STUB_NOT_FOUND"] = "1"
            try:
                golden = self._golden(tmp, [{
                    "column": "c", "id": "i", "fen": "F", "guide": None,
                    "mate": 3, "nodes": 10, "child_evals": 20}])
                new = Path(tmp) / "v2.json"
                rc = identity.main(["--bin", binary, "--expect",
                                    str(golden), "--write", str(new)])
            finally:
                del os.environ["STUB_NOT_FOUND"]
            self.assertEqual(rc, 1)
            self.assertFalse(new.exists())

    def test_repeat_identical_and_diverging_bytes(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(PROVE_STUB, tmp)
            rc = identity.main(["--bin", binary, "--repeat", "x=FEN"])
            self.assertEqual(rc, 0)
            os.environ["STUB_PROOF_BYTES"] = str(os.getpid())
            try:
                # same bytes -> still identical; change per call needs a stub
                # that varies; here just check flag plumbing stays green
                rc = identity.main(["--bin", binary, "--repeat", "x=FEN"])
                self.assertEqual(rc, 0)
            finally:
                del os.environ["STUB_PROOF_BYTES"]

    def test_golden_matches_plan20_gate4(self):
        golden = json.loads((HERE / "golden/tree-v1.json").read_text())
        gate4 = json.loads((PLAN20 / "gate4.json").read_text())
        fen = {}
        for s in ("goal-v1", "matched-v1", "guard"):
            for c in json.loads(
                    (HERE / f"sets/{s}.json").read_text())["cells"]:
                fen[c["id"]] = c["fen"]
        self.assertEqual(len(golden["searches"]), 48)
        for s in golden["searches"]:
            want = gate4[s["column"]]["cells"][s["id"]]["got"]
            self.assertEqual({k: s[k] for k in want}, want)
            self.assertEqual(s["fen"], fen[s["id"]])
            self.assertEqual(s["guide"],
                             "hand" if s["column"] == "guard" else None)


class CensusTests(unittest.TestCase):
    def test_plan19_row_matches_census_json(self):
        expected = json.loads((PLAN19 / "census.json").read_text())
        moves = {}
        for cell in expected["cells"]:
            cid = cell["id"]
            moves[("candidate", cid)] = cell["our_first_move"]
            moves[("reference", cid)] = cell["ref_first_move"]
        with tempfile.TemporaryDirectory() as tmp:
            mapping = {}
            for (side, cid), move in moves.items():
                mapping[f"{side}/{cid}"] = {"move": move}
            script = ("#!{py}\nimport json, sys\n"
                      "m = %s\n"
                      "p = sys.argv[2]\n"
                      "key = p.split('/')[-2] + '/' + "
                      "p.split('/')[-1].split('.')[0]\n"
                      "print(json.dumps(m[key]))\n" % repr(mapping))
            binary = stub(script, tmp)
            out = census.census(PLAN19 / "goal-strong", binary, 1.15)
        for key in ("row_geomean", "claimed", "threshold",
                    "log_node_excess", "geomean_with_class_excess_removed",
                    "class_with_more_excess"):
            a, b = out[key], expected[key]
            if isinstance(a, float):
                self.assertAlmostEqual(a, b, delta=1e-9, msg=key)
            elif isinstance(a, dict):
                for k in a:
                    self.assertAlmostEqual(a[k], b[k], delta=1e-9,
                                           msg=f"{key}.{k}")
            else:
                self.assertEqual(a, b, key)
        for got, want in zip(out["cells"], expected["cells"]):
            for key, want_v in want.items():
                got_v = got[key]
                if isinstance(want_v, float):
                    self.assertAlmostEqual(got_v, want_v, delta=1e-9,
                                           msg=f"{got['id']}.{key}")
                else:
                    self.assertEqual(got_v, want_v,
                                     msg=f"{got['id']}.{key}")

    def test_missing_proof_gives_nulls(self):
        with tempfile.TemporaryDirectory() as tmp:
            row = Path(tmp)
            summary = {"geomean": 1.2, "cells": [{
                "id": "x", "factor": 2.0,
                "cand": {"mate": 5, "nodes": 100, "median_wall_s": 1.0},
                "ref": {"mate": 4, "nodes": 50, "median_wall_s": 1.0}}]}
            (row / "summary.json").write_text(json.dumps(summary))
            binary = stub(LINE_STUB, tmp)
            out = census.census(row, binary, 1.15)
            cell = out["cells"][0]
            self.assertIsNone(cell["our_first_move"])
            self.assertIsNone(cell["ref_first_move"])
            self.assertIsNone(cell["other_line"])
            self.assertEqual(cell["class"], "longer")


class DecomposeTests(unittest.TestCase):
    def test_parallel_plan3_row_bands(self):
        out = decompose.decompose(PAR_PLAN3 / "goal-strong")
        bands = out["bands"]
        self.assertEqual(bands["all"]["count"], 20)
        self.assertAlmostEqual(bands["all"]["W"], 1.0828, places=4)
        self.assertAlmostEqual(bands["all"]["N"], 1.0156, places=4)
        self.assertEqual(bands["short"]["count"], 7)
        self.assertAlmostEqual(bands["short"]["W"], 1.0344, places=4)
        self.assertEqual(bands["long"]["count"], 12)
        self.assertAlmostEqual(bands["long"]["W"], 1.1396, places=4)
        self.assertAlmostEqual(bands["long"]["N"], 1.0628, places=4)
        self.assertAlmostEqual(bands["long"]["P"], 1.0727, places=4)

    def _row(self, tmp, cells, rows):
        row = Path(tmp)
        (row / "summary.json").write_text(json.dumps({"cells": cells}))
        (row / "results.json").write_text(json.dumps({"rows": rows}))
        return decompose.decompose(row)

    def test_ms_resolution_nulls_and_band_edges(self):
        def cell(cid, status="claimed"):
            return {"id": cid, "status": status,
                    "ref": {"mate": 3}, "cand": {"mate": 4}}

        def run(cid, side, wall_s, ms, nodes, found=True):
            return {"id": cid, "side": side, "found": found,
                    "wall_s": wall_s, "ms": ms, "nodes": nodes}

        with tempfile.TemporaryDirectory() as tmp:
            out = self._row(tmp, [cell("edge-mid"), cell("edge-long"),
                                  cell("short"), cell("skipped", "stalled")],
                            [run("edge-mid", "ref", 0.2, 50, 100),
                             run("edge-mid", "cand", 0.2, 60, 120),
                             run("edge-long", "ref", 0.5, 10, 50),
                             run("edge-long", "cand", 1.0, 30, 60),
                             run("short", "ref", 0.19, 40, 70),
                             run("short", "cand", 0.38, 80, 77),
                             run("skipped", "ref", 9.0, 9000, 9)])
            by_id = {c["id"]: c for c in out["cells"]}
            self.assertEqual(set(by_id), {"edge-mid", "edge-long", "short"})
            mid = by_id["edge-mid"]
            self.assertEqual(mid["band"], "mid")  # 0.2 is not < 0.2
            self.assertAlmostEqual(mid["W"], 1.0)
            self.assertAlmostEqual(mid["N"], 1.2)
            self.assertAlmostEqual(mid["S"], 1.2)
            self.assertAlmostEqual(mid["P"], 1.0)
            self.assertAlmostEqual(mid["ref_outside_ms"], 150.0)
            self.assertAlmostEqual(mid["cand_outside_ms"], 140.0)
            self.assertEqual(mid["ref_mate"], 3)
            self.assertEqual(mid["cand_mate"], 4)
            long = by_id["edge-long"]
            self.assertEqual(long["band"], "long")  # 0.5 is >= 0.5
            self.assertIsNone(long["S"])  # ref median ms 10 < 20
            self.assertIsNone(long["P"])
            self.assertAlmostEqual(long["W"], 2.0)
            self.assertAlmostEqual(long["N"], 1.2)
            short = by_id["short"]
            self.assertEqual(short["band"], "short")
            self.assertAlmostEqual(short["W"], 2.0)
            bands = out["bands"]
            self.assertEqual(bands["short"]["count"], 1)
            self.assertEqual(bands["mid"]["count"], 1)
            self.assertEqual(bands["long"]["count"], 1)
            self.assertEqual(bands["all"]["count"], 3)
            self.assertEqual(bands["all"]["timed_count"], 2)

    def test_unfound_runs_do_not_feed_medians(self):
        def cell(cid):
            return {"id": cid, "status": "claimed",
                    "ref": {"mate": 3}, "cand": {"mate": 4}}

        def run(cid, side, wall_s, ms, nodes, found=True):
            return {"id": cid, "side": side, "found": found,
                    "wall_s": wall_s, "ms": ms, "nodes": nodes}

        with tempfile.TemporaryDirectory() as tmp:
            out = self._row(tmp, [cell("x")],
                            [run("x", "ref", 0.3, 40, 100),
                             run("x", "ref", 9.9, 9000, 999, found=False),
                             run("x", "cand", 0.6, 80, 200)])
            c = out["cells"][0]
            self.assertAlmostEqual(c["ref_wall_s"], 0.3)
            self.assertAlmostEqual(c["W"], 2.0)

    def test_baseline_side_and_missing_ms(self):
        # A `--baseline-bin` row keys the left side `base` (cell key and
        # row side); the output keys stay `ref_*`. A found run without
        # `ms` nulls that side's ms and outside_ms, and the cell's S and P.
        def cell(cid):
            return {"id": cid, "status": "claimed",
                    "base": {"mate": 2}, "cand": {"mate": 4}}

        def run(cid, side, wall_s, nodes, ms="absent"):
            row = {"id": cid, "side": side, "found": True,
                   "wall_s": wall_s, "nodes": nodes}
            if ms != "absent":
                row["ms"] = ms
            return row

        with tempfile.TemporaryDirectory() as tmp:
            out = self._row(tmp, [cell("x"), cell("y")],
                            [run("x", "base", 0.6, 100, ms=500),
                             run("x", "cand", 1.2, 200, ms=1000),
                             run("y", "base", 0.6, 100),
                             run("y", "cand", 1.2, 200, ms=1000)])
            by_id = {c["id"]: c for c in out["cells"]}
            x = by_id["x"]
            self.assertEqual(x["band"], "long")
            self.assertAlmostEqual(x["W"], 2.0)
            self.assertAlmostEqual(x["N"], 2.0)
            self.assertAlmostEqual(x["S"], 2.0)
            self.assertAlmostEqual(x["P"], 1.0)
            self.assertEqual(x["ref_mate"], 2)
            y = by_id["y"]
            self.assertIsNone(y["ref_ms"])
            self.assertIsNone(y["ref_outside_ms"])
            self.assertAlmostEqual(y["cand_ms"], 1000)
            self.assertIsNone(y["S"])
            self.assertIsNone(y["P"])
            self.assertAlmostEqual(y["W"], 2.0)
            bands = out["bands"]
            self.assertEqual(bands["long"]["count"], 2)
            self.assertEqual(bands["long"]["timed_count"], 1)


PERF_STUB = """#!{py}
import os, sys
if len(sys.argv) > 1 and sys.argv[1] == "script":
    print(os.environ["STUB_PERF_OUT_TEXT"])
"""

READELF_STUB = """#!{py}
print("  LOAD  0x000000 0x0000000000001000 0x0000000000001000 "
      "0x000500 0x000500 R E 0x1000")
"""

NM_STUB = """#!{py}
print("0000000000001000 T A")
"""

ADDR2LINE_STUB = """#!{py}
import json, sys
for line in sys.stdin:
    if line.strip():
        print(json.dumps({"Symbol": [{
            "FileName": "/x/crates/atomic-470m1/src/dfpn/mid.rs",
            "FunctionName": "mid"}]}))
"""


class ProfileTests(unittest.TestCase):
    def test_area_of_file_maps(self):
        ours = {
            "/x/src/crates/atomic-470m1/src/dfpn/mid.rs": "search",
            "/x/atomic-movegen-2.11.0/src/types.rs": "rules",
            "crates/atomic-470m1/src/moves/check.rs": "rules",
            "crates/atomic-470m1/src/board.rs": "rules",
            "crates/atomic-470m1/src/types.rs": "rules",
            "crates/atomic-470m1/src/guide/nnue/x.rs": "guide",
            "crates/atomic-470m1/src/table/mod.rs": "table",
            "crates/atomic-470m1/src/proofs/x.rs": "proofs",
            "crates/atomic-470m1/src/format/x.rs": "proofs",
            "crates/atomic-470m1/src/walk.rs": "proofs",
            "crates/atomic-470m1/src/lines.rs": "proofs",
            "/x/src/src/app/write.rs": "proofs",
            "crates/atomic-470m1-check/src/lib.rs": None,
        }
        for path, area in ours.items():
            self.assertEqual(profile.area_of_file("ours", path), area, path)
        provari = {
            "/v/provari/src/dfpn/atomic.rs": "search",
            "provari/src/dfpn.rs": "search",
            "provari/src/clock.rs": "search",
            "provari/src/pause.rs": "search",
            "/r/shakmaty-syzygy-0.28.1/src/a.rs": "tablebases",
            "/r/shakmaty-0.30.2/src/bitboard.rs": "rules",
            "provari/src/board.rs": "rules",
            "provari/src/moves.rs": "rules",
            "provari/src/nnue/sfnnv20.rs": "guide",
            "provari/src/model.rs": "guide",
            "provari/src/table.rs": "table",
            "provari/src/format.rs": "proofs",
        }
        for path, area in provari.items():
            self.assertEqual(
                profile.area_of_file("provari", path), area, path)

    def test_classify_picks_innermost_non_library_frame(self):
        chain = [
            {"FileName": "/rustc/abc/library/core/src/range.rs",
             "FunctionName": "core_f"},
            {"FileName": "/x/crates/atomic-470m1/src/dfpn/mid.rs",
             "FunctionName": "mid"},
        ]
        self.assertEqual(profile.classify("ours", chain),
                         ("search", None, "mid"))

    def test_classify_fallthroughs(self):
        alloc = [{"FileName": "/rustc/h/library/alloc/src/vec/mod.rs",
                  "FunctionName": "push"}]
        self.assertEqual(profile.classify("ours", alloc),
                         ("libc/alloc", None, "push"))
        core = [{"FileName": "/rustc/h/library/core/src/bool.rs",
                 "FunctionName": "cf"}]
        self.assertEqual(profile.classify("ours", core),
                         ("other", "std:core/src/bool.rs", "cf"))
        noslash = [{"FileName": "?", "FunctionName": "some_sym"}]
        self.assertEqual(profile.classify("ours", noslash),
                         ("other", "sym:some_sym", "some_sym"))
        unmapped = [{"FileName": "/o/registry/src/othercrate-1.0/src/x.rs",
                     "FunctionName": "f"}]
        self.assertEqual(profile.classify("ours", unmapped),
                         ("other", "othercrate-1.0/src/x.rs", "f"))

    def test_perf_costs(self):
        with tempfile.TemporaryDirectory() as tmp:
            tools = Path(tmp) / "tools"
            tools.mkdir()
            stub(PERF_STUB, tools, "perf")
            stub(READELF_STUB, tools, "readelf")
            binary = Path(tmp) / "bin"
            binary.write_text("x")
            perf_out = f"""header line, not a sample
 1000 ffffffff81000001 ([unknown])
 2000 00007f00aabb (/lib/aarch64-linux-gnu/libc.so.6+0x2000)
 3000 00007fffcc00 ([vdso]+0x100)
 4000 000000001010 ({binary}+0x10)
 5000 000000001020 ({binary}+0x10)
 6000 00000000dead (/usr/lib/libfoo.so+0x33)
"""
            env = {"PATH": f"{tools}:{os.environ['PATH']}",
                   "STUB_PERF_OUT_TEXT": perf_out}
            with mock.patch.dict(os.environ, env):
                costs, samples = profile.perf_costs(tmp + "/p.data", binary)
            self.assertEqual(samples, 6)
            self.assertEqual(costs[("kernel", None)], 1000)
            self.assertEqual(costs[("system", None)], 5000)
            # Load segment: file offset 0x10 -> vaddr 0x1010; summed.
            self.assertEqual(costs[("binary", 0x1010)], 9000)
            self.assertEqual(costs[("dso", "libfoo.so")], 6000)
            self.assertEqual(len(costs), 4)

    def test_callgrind_costs(self):
        with tempfile.TemporaryDirectory() as tmp:
            tools = Path(tmp) / "tools"
            tools.mkdir()
            stub(NM_STUB, tools, "nm")
            binary = Path(tmp) / "bin"
            binary.write_text("x")
            cg = Path(tmp) / "cg.out"
            cg.write_text(f"""events: Ir
ob={binary}
fn=A
0x2000 100
0x2010 50
calls=3 0x9000
0x2030 999
0x2040 70
ob=/lib/aarch64-linux-gnu/libc.so.6
fn=malloc
0x1000 40
ob=/usr/lib/libz.so.1
fn=comp
0x5000 5
""")
            with mock.patch.dict(
                    os.environ, {"PATH": f"{tools}:{os.environ['PATH']}"}):
                costs, evidence = profile.callgrind_costs(cg, binary)
            # bias = first executed address 0x2000 - nm address 0x1000.
            self.assertEqual(evidence["bias"], 0x1000)
            self.assertEqual(evidence["matched_functions"], 1)
            self.assertEqual(costs[("binary", 0x1000)], 100)
            self.assertEqual(costs[("binary", 0x1010)], 50)
            self.assertEqual(costs[("binary", 0x1040)], 70)
            self.assertNotIn(("binary", 0x1030), costs)  # calls= cost line
            self.assertEqual(costs[("system", None)], 40)
            self.assertEqual(costs[("dso", "libz.so.1")], 5)

    def test_tally(self):
        with tempfile.TemporaryDirectory() as tmp:
            resolver = profile.Resolver(Path(tmp) / "bin", "ours")
            resolver.cache = {
                0x1010: ("search", None, "mid"),
                0x2000: ("other", "std:core/src/bool.rs", "coref"),
            }
            resolver.files = {
                0x1010: "/x/crates/atomic-470m1/src/dfpn/mid.rs",
                0x2000: None,
            }
            costs = {("kernel", None): 10, ("system", None): 20,
                     ("binary", 0x1010): 30, ("binary", 0x2000): 40,
                     ("dso", "libz.so.1"): 5}
            out = profile.tally(costs, resolver, 10)
            self.assertEqual(out["total"], 105)
            areas = out["areas"]
            self.assertEqual(areas["kernel"], 10)
            self.assertEqual(areas["libc/alloc"], 20)
            self.assertEqual(areas["search"], 30)
            self.assertEqual(areas["other"], 45)
            self.assertEqual(areas["guide"], 0)
            self.assertEqual(out["other"],
                             {"std:core/src/bool.rs": 40, "dso:libz.so.1": 5})
            self.assertEqual(out["functions"],
                             {"other | coref": 40, "search | mid": 30})
            self.assertEqual(out["files"],
                             {"other | -": 40,
                              "search | src/dfpn/mid.rs": 30})

    def test_chosen_file(self):
        frames = [
            {"FileName": "/rustc/h/library/core/src/range.rs",
             "FunctionName": "cf"},
            {"FileName": "/x/crates/atomic-470m1/src/dfpn/mid.rs",
             "FunctionName": "mid"},
        ]
        self.assertEqual(
            profile.chosen_file(frames),
            "/x/crates/atomic-470m1/src/dfpn/mid.rs")
        self.assertIsNone(profile.chosen_file(frames[:1]))
        self.assertIsNone(profile.chosen_file(
            [{"FileName": "?", "FunctionName": "sym"}]))
        self.assertIsNone(profile.chosen_file([]))

    def test_resolver_uses_cached_and_stub_addr2line(self):
        with tempfile.TemporaryDirectory() as tmp:
            tools = Path(tmp) / "tools"
            tools.mkdir()
            stub(ADDR2LINE_STUB, tools, "llvm-addr2line")
            resolver = profile.Resolver(Path(tmp) / "bin", "ours")
            resolver.cache[0x1] = ("kernel", None, "cached")
            with mock.patch.dict(
                    os.environ, {"PATH": f"{tools}:{os.environ['PATH']}"}):
                resolver.resolve([0x1, 0x1010, 0x2020])
            self.assertEqual(resolver[0x1], ("kernel", None, "cached"))
            self.assertEqual(resolver[0x1010], ("search", None, "mid"))
            self.assertEqual(resolver[0x2020], ("search", None, "mid"))
            self.assertEqual(
                resolver.files[0x1010],
                "/x/crates/atomic-470m1/src/dfpn/mid.rs")

    def _plain_rows(self):
        def row(cid, side, wall, ms, nodes, mate, ce, repeat):
            return {"id": cid, "side": side, "repeat": repeat,
                    "found": True, "wall_s": wall, "ms": ms,
                    "nodes": nodes, "mate": mate, "child_evals": ce}
        rows = [row("FIX", "ref", 0.01, 5, 161, 7, 0, 1),
                row("FIX", "cand", 0.02, 5, 161, 7, 0, 1)]
        for cid, ref, cand in (
                # ref c1 has no child_evals (a provari side does not):
                # _median_found skips None keys, median None.
                ("c1", (1.01, 1000, 1000, 3, None),
                 (2.02, 2000, 2000, 3, 800)),
                ("c2", (0.51, 500, 500, 4, 200),
                 (1.02, 1000, 800, 4, 640))):
            for side, (wall, ms, nodes, mate, ce) in (
                    ("ref", ref), ("cand", cand)):
                for repeat in (1, 2):
                    rows.append(row(cid, side, wall, ms, nodes, mate, ce,
                                    repeat))
        return rows

    def _profile_runs(self):
        def run(side, cell, ms, search_ns, kernel_ns, samples, nodes,
                mate, ce):
            areas = dict.fromkeys(profile.AREAS, 0)
            areas["search"] = search_ns
            areas["kernel"] = kernel_ns
            return {"side": side, "cell": cell, "ms": ms,
                    "areas": areas, "samples": samples,
                    "total": search_ns + kernel_ns, "nodes": nodes,
                    "mate": mate, "child_evals": ce}
        # Search Ir chosen so scaled time minus the fixed mean is a round
        # number of us/node; see the expectations in test_report.
        return [
            run("ref", "c1", 2000, 1_002_000_000, 100_000_000, 4000,
                1000, 3, None),
            run("ref", "c1", 4000, 2_008_000_000, 200_000_000, 4000,
                1000, 3, None),
            run("cand", "c1", 4000, 2_404_000_000, 0, 4000, 2000, 3, 800),
            run("cand", "c1", 8000, 4_808_000_000, 0, 4000, 2000, 3, 800),
            run("ref", "c2", 1000, 400_000_000, 0, 4000, 500, 4, 200),
            run("ref", "c2", 2000, 800_000_000, 0, 4000, 500, 4, 200),
            run("cand", "c2", 2000, 1_000_000_000, 0, 4000, 800, 4, 640),
            run("cand", "c2", 2000, 1_000_000_000, 0, 4000, 801, 4, 640),
        ]

    def test_report(self):
        def fix_run(side, search_ns):
            areas = dict.fromkeys(profile.AREAS, 0)
            areas["search"] = search_ns
            return {"side": side, "cell": "FIX", "areas": areas,
                    "samples": 100, "ms": 5, "nodes": 161}
        fixed = {"runs": [fix_run("ref", 1_000_000),
                          fix_run("cand", 2_000_000)]}
        prof = {"runs": self._profile_runs()}
        with tempfile.TemporaryDirectory() as tmp:
            row = Path(tmp)
            (row / "results.json").write_text(
                json.dumps({"rows": self._plain_rows()}))
            out = profile.report(prof, fixed, row, "FIX")
        floor = out["floor"]
        self.assertEqual(floor["ref"]["F_s"], 0.01)
        self.assertEqual(floor["cand"]["F_s"], 0.02)
        self.assertAlmostEqual(out["fixed_area_s"]["ref"]["search"], 0.001)
        self.assertAlmostEqual(out["fixed_area_s"]["cand"]["search"], 0.002)

        # c1 ref: scale ms 0.5 -> (1.002e9*0.5/1e9 - 0.001)/1000*1e6 = 500;
        # second run 0.4e9-scale -> 501; mean 500.5, range 1. Kernel 50.
        c1 = out["cells"]["c1"]
        self.assertEqual(c1["ref"]["nodes"], 1000)
        self.assertAlmostEqual(c1["ref"]["search_s"], 1.0)
        self.assertAlmostEqual(c1["ref"]["P_wall_us"], 1000.0)
        self.assertAlmostEqual(c1["ref"]["areas_us"]["search"], 500.5)
        self.assertAlmostEqual(c1["ref"]["range_us"]["search"], 1.0)
        self.assertAlmostEqual(c1["ref"]["areas_us"]["kernel"], 50.0)
        self.assertAlmostEqual(c1["ref"]["unsampled_us"], 449.5)
        self.assertEqual(c1["ref"]["repeats"], 2)
        self.assertEqual(c1["ref"]["samples"], 8000)
        # ref c1's child_evals are None on both sides: still equal.
        self.assertTrue(c1["ref"]["counters_equal"])
        self.assertEqual(c1["ref"]["profiled_ms_ratio"], [2.0, 4.0])
        # c1 cand: (2.404e9*0.5 - 0.002e9)/2000 -> 600 both runs.
        self.assertAlmostEqual(c1["cand"]["areas_us"]["search"], 600.0)
        self.assertAlmostEqual(c1["cand"]["unsampled_us"], 400.0)
        self.assertAlmostEqual(c1["delta_us"]["search"], 99.5)
        self.assertAlmostEqual(c1["delta_us"]["unsampled"], -49.5)
        self.assertAlmostEqual(c1["delta_P_wall_us"], 0.0)

        c2 = out["cells"]["c2"]
        self.assertAlmostEqual(c2["ref"]["areas_us"]["search"], 398.0)
        self.assertAlmostEqual(c2["cand"]["areas_us"]["search"], 622.5)
        self.assertAlmostEqual(c2["ref"]["unsampled_us"], 602.0)
        self.assertAlmostEqual(c2["cand"]["unsampled_us"], 627.5)
        self.assertAlmostEqual(c2["delta_us"]["search"], 224.5)
        self.assertAlmostEqual(c2["delta_us"]["unsampled"], 25.5)
        self.assertAlmostEqual(c2["delta_P_wall_us"], 250.0)
        self.assertTrue(c2["ref"]["counters_equal"])
        self.assertFalse(c2["cand"]["counters_equal"])  # nodes 801 vs 800

        s = out["areas"]["search"]
        self.assertAlmostEqual(s["mean_delta_us"], 162.0)
        self.assertEqual(s["same_sign_cells"], 2)
        self.assertEqual(s["cells"], 2)
        self.assertAlmostEqual(s["noise_range_us"], 0.5)
        self.assertAlmostEqual(s["mean_ref_us"], (500.5 + 398.0) / 2)
        self.assertAlmostEqual(s["mean_cand_us"], (600.0 + 622.5) / 2)
        uns = out["areas"]["unsampled"]
        self.assertAlmostEqual(uns["mean_delta_us"], -12.0)
        self.assertEqual(uns["same_sign_cells"], 1)
        self.assertIsNone(uns["noise_range_us"])
        ker = out["areas"]["kernel"]
        self.assertAlmostEqual(ker["mean_delta_us"], -25.0)
        self.assertEqual(ker["same_sign_cells"], 1)
        zero = out["areas"]["guide"]
        self.assertEqual(zero["same_sign_cells"], 0)
        self.assertEqual(zero["mean_delta_us"], 0.0)

    def test_collect_record_repeats_short_cells(self):
        with tempfile.TemporaryDirectory() as tmp:
            b1 = stub(PROVE_STUB, tmp, "b1")
            b2 = stub(PROVE_STUB, tmp, "b2")
            args, shared = profile.parse([
                "record", "--side", "ref", b1, "ours",
                "--side", "cand", b2, "provari",
                "--cells", "c1=fen1", "c2=fen2",
                "--repeats", "1", "--min-samples", "100",
                "--max-repeats", "3", "--raw", str(Path(tmp) / "raw")])
            calls = []

            def fake_record(side, cell, repeat, args, full, raw, resolvers):
                calls.append((repeat, cell["id"], side[0]))
                return {"side": side[0], "cell": cell["id"],
                        "repeat": repeat,
                        "samples": 40 if cell["id"] == "c1" else 200,
                        "ms": 7, "found": True}

            saved = profile.record_run
            profile.record_run = fake_record
            try:
                out = profile.collect(args, shared)
            finally:
                profile.record_run = saved
            # c1 totals 40 samples a side per round, under --min-samples
            # 100 until max_repeats; c2 (200) stops after the mandatory
            # round. Odd repeats swap sides.
            self.assertEqual(calls, [
                (0, "c1", "ref"), (0, "c1", "cand"),
                (0, "c2", "ref"), (0, "c2", "cand"),
                (1, "c1", "cand"), (1, "c1", "ref"),
                (2, "c1", "ref"), (2, "c1", "cand")])
            self.assertEqual(out["mode"], "record")
            self.assertEqual(len(out["runs"]), 8)
            self.assertEqual(out["min_samples"], 100)

    def test_collect_repeats_above_max_repeats(self):
        # The record loop runs max(--repeats, --max-repeats) rounds: a
        # larger --repeats is honoured, --max-repeats never shortens it.
        with tempfile.TemporaryDirectory() as tmp:
            b1 = stub(PROVE_STUB, tmp, "b1")
            b2 = stub(PROVE_STUB, tmp, "b2")
            args, shared = profile.parse([
                "record", "--side", "ref", b1, "ours",
                "--side", "cand", b2, "provari",
                "--cells", "c1=fen1", "c2=fen2",
                "--repeats", "5", "--max-repeats", "3",
                "--min-samples", "100", "--raw", str(Path(tmp) / "raw")])
            calls = []

            def fake_record(side, cell, repeat, args, full, raw, resolvers):
                calls.append((repeat, cell["id"], side[0]))
                return {"side": side[0], "cell": cell["id"],
                        "repeat": repeat, "samples": 200,
                        "ms": 7, "found": True}

            saved = profile.record_run
            profile.record_run = fake_record
            try:
                out = profile.collect(args, shared)
            finally:
                profile.record_run = saved
            repeats = {r: [c for rr, c, s in calls if rr == r]
                       for r in range(5)}
            for r in range(5):
                self.assertEqual(len(repeats[r]), 4)  # 2 cells x 2 sides
            self.assertEqual(repeats[1], ["c1", "c1", "c2", "c2"])
            self.assertEqual(len(out["runs"]), 20)


class DivergenceTests(unittest.TestCase):
    def _tree(self, tmp, ours_map, theirs_map):
        ours = Path(tmp) / "o.pvr"
        theirs = Path(tmp) / "t.pvr"
        ours.write_text(json.dumps(ours_map))
        theirs.write_text(json.dumps(theirs_map))
        binary = stub(LINE_STUB, tmp)
        return binary, ours, theirs

    def test_divergence_after_one_step(self):
        root = "fen root"
        after = "fen after"
        with tempfile.TemporaryDirectory() as tmp:
            binary, o, t = self._tree(
                tmp,
                {"": {"fen": root, "move": "e4", "moves": 10,
                      "defences": [["d5", 9], ["Nf6", 8]]},
                 "e4 d5": {"fen": after, "move": "exd5", "moves": 9,
                           "defences": []}},
                {"": {"fen": root, "move": "e4", "moves": 8,
                      "defences": [["d5", 7], ["Nf6", 8]]},
                 "e4 d5": {"fen": after, "move": "c4", "moves": 9,
                           "defences": []}})
            out = divergence.diverge(binary, o, t)
            self.assertEqual(out["divergence"]["fen"], after)
            self.assertEqual(out["divergence"]["ours"]["move"], "exd5")
            self.assertEqual(out["divergence"]["theirs"]["move"], "c4")
            # defence choice: d5 has diff 9-7=2 vs Nf6 8-8=0 -> d5
            self.assertEqual(out["path"][0]["defence"]["san"], "d5")

    def test_tie_break_prefers_larger_ours_then_san(self):
        root = "fen root"
        with tempfile.TemporaryDirectory() as tmp:
            binary, o, t = self._tree(
                tmp,
                {"": {"fen": root, "move": "e4", "moves": 10,
                      "defences": [["a", 6], ["b", 9], ["c", 9]]},
                 "e4 c": {"fen": "x", "move": "m", "moves": 1,
                          "defences": []}},
                {"": {"fen": root, "move": "e4", "moves": 8,
                      "defences": [["a", 5], ["b", 8], ["c", 7]]},
                 "e4 c": {"fen": "x", "move": "m", "moves": 1,
                          "defences": []}})
            out = divergence.diverge(binary, o, t)
            # diffs: a:1, b:1, c:2 -> largest diff wins -> c
            self.assertEqual(out["path"][0]["defence"]["san"], "c")
            self.assertIsNone(out["divergence"])

    def test_terminal_no_divergence(self):
        root = "fen root"
        with tempfile.TemporaryDirectory() as tmp:
            binary, o, t = self._tree(
                tmp,
                {"": {"fen": root, "move": "Qxf7", "moves": 1,
                      "defences": []}},
                {"": {"fen": root, "move": "Qxf7", "moves": 1,
                      "defences": []}})
            out = divergence.diverge(binary, o, t)
            self.assertIsNone(out["divergence"])

    def test_prove_flag_runs_one_search(self):
        both = ("#!{py}\nimport json, os, sys\n"
                "log = os.environ.get('STUB_LOG')\n"
                "if log:\n"
                "    open(log, 'a').write(json.dumps(sys.argv[1:]) + '\\n')\n"
                "if sys.argv[1] == 'line':\n"
                "    m = json.load(open(sys.argv[2]))\n"
                "    print(json.dumps(m[' '.join(sys.argv[3:])]))\n"
                "else:\n"
                "    print(json.dumps({'found': True, 'mate': 2,"
                " 'nodes': 5}))\n")
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "log.jsonl"
            ours = Path(tmp) / "o.pvr"
            theirs = Path(tmp) / "t.pvr"
            ours.write_text(json.dumps({"": {
                "fen": "fen r", "move": "a", "moves": 5, "defences": []}}))
            theirs.write_text(json.dumps({"": {
                "fen": "fen r", "move": "b", "moves": 3, "defences": []}}))
            binary = stub(both, tmp)
            out = Path(tmp) / "d.json"
            old = os.environ.copy()
            os.environ["STUB_LOG"] = str(log)
            try:
                divergence.main(["--bin", binary, "--ours", str(ours),
                                 "--theirs", str(theirs), "--prove", "1",
                                 "--out", str(out)])
            finally:
                os.environ.clear()
                os.environ.update(old)
            data = json.loads(out.read_text())
            self.assertEqual(data["divergence"]["ours"]["move"], "a")
            self.assertEqual(data["prove"]["mate"], 2)
            calls = [json.loads(line)
                     for line in log.read_text().splitlines()]
            prove = next(c for c in calls if c[0] == "prove")
            self.assertEqual(prove[prove.index("--threads") + 1], "1")

    def test_row_prefix_lookup(self):
        row = PLAN20 / "goal-strong"
        ours, theirs, mates = divergence.from_row(row, "61e7")
        self.assertEqual(mates["id"][:4], "61e7")
        self.assertTrue(str(ours).endswith(".pvr"))
        with self.assertRaises(SystemExit):
            divergence.from_row(row, "1")


class ProofdbTests(unittest.TestCase):
    def _bins(self, root):
        (root / "bin").mkdir()
        (root / "oracle").mkdir()
        return (stub(PROOFDB_STUB, root / "bin", "470MI"),
                stub(PROOFDB_STUB, root / "oracle", "provari"))

    def _set(self, root):
        path = root / "set.json"
        path.write_text(json.dumps({
            "cells": [{"id": "a", "fen": "FEN A"},
                      {"id": "b", "fen": "FEN B"}],
            "strong": ["a", "b"], "held_out": []}))
        return path

    def test_cold_argv_pinning_json_and_checkers(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ours, prov = self._bins(root)
            setfile = self._set(root)
            log = root / "log.jsonl"
            out = root / "cold"
            scratch = root / "scratch"
            env = {"STUB_LOG": str(log),
                   "STUB_DEFAULT_THREADS": str(proofdb.available_cpus())}
            with mock.patch.dict(os.environ, env, clear=False):
                rc = proofdb.main([
                    "cold", "--bin", ours, "--provari", prov,
                    "--set", str(setfile), "--split", "strong",
                    "--out", str(out), "--scratch", str(scratch),
                    "--configs", "defaults,one-thread"])
            self.assertEqual(rc, 0)
            calls = [json.loads(line) for line in log.read_text().splitlines()]
            prove = [c for c in calls if c and c[0] == "prove"]
            self.assertEqual(len(prove), 4)
            defaults = [c for c in prove if "--threads" not in c]
            ones = [c for c in prove if "--threads" in c]
            self.assertEqual(len(defaults), 2)
            self.assertEqual(len(ones), 2)
            for call in defaults + ones:
                self.assertEqual(call[call.index("--seconds") + 1], "10")
                self.assertEqual(call[call.index("--memory") + 1], "192")
                self.assertEqual(call[call.index("--seed") + 1], "0")
                self.assertIn("--json", call)
                self.assertIn("--db", call)
                self.assertIn("--proofs", call)
            for call in ones:
                self.assertEqual(call[call.index("--threads") + 1], "1")
            checks = [c for c in calls if c and c[0] == "check"]
            self.assertEqual(len(checks), 8)
            data = json.loads((out / "results.json").read_text())
            self.assertEqual(set(data["configs"]), {"defaults", "one-thread"})
            for name in ("defaults", "one-thread"):
                self.assertEqual(data["configs"][name]["expected_threads"],
                                 proofdb.expected_threads(name))
                cells = data["configs"][name]["cells"]
                self.assertEqual([c["id"] for c in cells], ["a", "b"])
                db_paths = set()
                for cell in cells:
                    self.assertTrue(cell["found"])
                    self.assertEqual(cell["exit"], 0)
                    self.assertIsNotNone(cell["stats"])
                    self.assertIsNotNone(cell["verify"])
                    self.assertTrue(cell["check"]["ours"]["valid"])
                    self.assertTrue(cell["check"]["provari"]["valid"])
                    self.assertTrue((out / cell["proof"]).is_file())
                    self.assertTrue(Path(cell["db_path"]).is_file())
                    db_paths.add(cell["db_path"])
                    if name == "one-thread":
                        self.assertTrue(cell["pinned"])
                        self.assertEqual(cell["cpu"], "4")
                    else:
                        self.assertFalse(cell["pinned"])
                        self.assertIsNone(cell["cpu"])
                self.assertEqual(len(db_paths), 2)

            def keys(value):
                if isinstance(value, dict):
                    for key, item in value.items():
                        yield key
                        yield from keys(item)
                elif isinstance(value, list):
                    for item in value:
                        yield from keys(item)

            self.assertFalse(any("factor" in key.lower()
                                 or "geomean" in key.lower()
                                 for key in keys(data)))
            pinned = proofdb.build_argv(
                "BIN", "FEN", ["--threads", "1"], "4",
                which=lambda _: "/usr/bin/taskset")
            self.assertEqual(pinned[:4], ["taskset", "-c", "4", "BIN"])
            free = proofdb.build_argv(
                "BIN", "FEN", [], None,
                which=lambda _: "/usr/bin/taskset")
            self.assertEqual(free[0], "BIN")

    def test_thread_mismatch_and_checker_disagreement(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ours, prov = self._bins(root)
            setfile = self._set(root)
            base = ["cold", "--bin", ours, "--provari", prov,
                    "--set", str(setfile), "--split", "strong",
                    "--configs", "one-thread"]
            with mock.patch.dict(os.environ,
                                 {"STUB_THREADS_OVERRIDE": "2"},
                                 clear=False):
                with self.assertRaises(SystemExit) as ctx:
                    proofdb.main(base + ["--out", str(root / "o1"),
                                         "--scratch", str(root / "s1")])
            self.assertIn("effective threads", str(ctx.exception))
            with mock.patch.dict(os.environ,
                                 {"STUB_OURS_VALID": "1",
                                  "STUB_PROVARI_VALID": "0"},
                                 clear=False):
                with self.assertRaises(SystemExit) as ctx:
                    proofdb.main(base + ["--out", str(root / "o2"),
                                         "--scratch", str(root / "s2")])
            self.assertIn("proof rejected", str(ctx.exception))

    def test_prefill_union_order_and_rejects_non_header(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            header = b"470M1PDB" + (1).to_bytes(2, "little") + b"\x00\x00"

            def frame(byte):
                return ((1).to_bytes(4, "little")
                        + (20).to_bytes(4, "little")
                        + bytes([byte]) * 20 + b"\x00\x00\x00\x00")

            a = root / "a.db"
            b = root / "b.db"
            a.write_bytes(header + frame(1))
            b.write_bytes(header + frame(2))
            target = root / "union.db"
            meta = proofdb.union_frames([("b", b), ("a", a)], target)
            self.assertEqual(meta["order"], ["a", "b"])
            self.assertEqual(target.read_bytes(),
                             header + frame(1) + frame(2))
            bad = root / "bad.db"
            bad.write_bytes(b"OPAQUE" + frame(3))
            with self.assertRaises(SystemExit) as ctx:
                proofdb.union_frames([("b", b), ("x", bad)],
                                     root / "u2.db")
            self.assertIn("non-header", str(ctx.exception))
            (root / "bin").mkdir()
            ours = stub(PROOFDB_STUB, root / "bin", "470MI")
            with self.assertRaises(SystemExit):
                proofdb.main([
                    "prefill", "--bin", ours,
                    "--out", str(root / "prefill.json"),
                    "--target", str(root / "u3.db"),
                    "--source", f"bad={bad}"])


if __name__ == "__main__":
    unittest.main()


class CpuPinTests(unittest.TestCase):
    """`--cpu` is a taskset list string passed through to `prove`."""

    def test_cpu_list_string_reaches_taskset(self):
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "log.jsonl"
            env = dict(os.environ, STUB_LOG=str(log))
            binary = stub(PROVE_STUB, tmp)
            old = os.environ.copy()
            os.environ.update(env)
            try:
                ab.main(["--side", "one", binary, "--side", "two", binary,
                         "--cells", "x=FEN", "--repeats", "1", "--cpu", "0-3",
                         "--out", str(Path(tmp) / "ab.json"), "--",
                         "--evals", "1", "--json"])
            finally:
                os.environ.clear()
                os.environ.update(old)
            data = json.loads((Path(tmp) / "ab.json").read_text())
            for row in data["runs"]:
                self.assertEqual(row["cpu"], "0-3")
                self.assertTrue(row["pinned"] or not shutil.which("taskset"))

    def test_prove_records_the_cpu_list(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(PROVE_STUB, tmp)
            row = runs.prove(binary, "FEN", ["--evals", "1", "--json"],
                             cpu="0,2")
            self.assertEqual(row["cpu"], "0,2")
            unpinned = runs.prove(binary, "FEN", ["--evals", "1", "--json"],
                                  cpu=None)
            self.assertIsNone(unpinned["cpu"])


class StressTests(unittest.TestCase):
    def _run(self, tmp, extra, env=None):
        log = Path(tmp) / "log.jsonl"
        binary = stub(PROVE_STUB, tmp, name="cand")
        provari = stub(PROVE_STUB, tmp, name="provari")
        out = Path(tmp) / "stress.json"
        proofs = Path(tmp) / "proofs"
        old = os.environ.copy()
        os.environ["STUB_LOG"] = str(log)
        if env:
            os.environ.update(env)
        try:
            rc = stress.main(["--bin", binary, "--provari", provari,
                              "--cells", "x=FEN", "--repeats", "2",
                              "--proofs", str(proofs), "--out", str(out),
                              *extra])
        finally:
            os.environ.clear()
            os.environ.update(old)
        calls = [json.loads(line) for line in log.read_text().splitlines()]
        data = json.loads(out.read_text())
        return rc, calls, data

    def test_found_valid_and_threads_passthrough(self):
        with tempfile.TemporaryDirectory() as tmp:
            rc, calls, data = self._run(tmp, [])
            self.assertEqual(rc, 0)
            proves = [c for c in calls if c[0] == "prove"]
            self.assertEqual(len(proves), 2)
            for call in proves:
                self.assertNotIn("--threads", call)
            self.assertEqual(data["summary"]["threads_seen"], [4])
            self.assertEqual(data["summary"]["accepted_both"], 2)
            self.assertEqual(data["summary"]["vetoes"], 0)
            self.assertTrue(all(r["threads"] == 4 for r in data["rows"]))
        with tempfile.TemporaryDirectory() as tmp:
            rc, calls, data = self._run(tmp, ["--threads", "2"])
            self.assertEqual(rc, 0)
            proves = [c for c in calls if c[0] == "prove"]
            for call in proves:
                self.assertEqual(
                    call[call.index("--threads") + 1], "2", call)
            self.assertEqual(data["summary"]["threads_seen"], [2])

    def test_stalls_do_not_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            rc, calls, data = self._run(tmp, [], env={"STUB_NOT_FOUND": "1"})
            self.assertEqual(rc, 0)
            self.assertEqual(data["summary"]["stalls"], 2)
            self.assertEqual(data["summary"]["found"], 0)
            self.assertEqual(data["cells"]["x"]["stalls"], 2)

    def test_a_checker_rejection_is_a_veto(self):
        with tempfile.TemporaryDirectory() as tmp:
            rc, calls, data = self._run(tmp, [], env={"STUB_INVALID": "1"})
            self.assertEqual(rc, 1)
            self.assertEqual(data["summary"]["vetoes"], 2)

    def test_tally_counts_tails_and_overruns(self):
        rows = [{"cell": "x", "wall_s": w, "found": True, "stall": False,
                 "veto": False, "panic": False, "returncode": 0,
                 "threads": 4}
                for w in (1.0, 1.0, 1.0, 1.0, 5.0)]
        out = stress.tally(rows, cap=3.0)
        self.assertEqual(out["cells"]["x"]["tails"], 1)
        self.assertEqual(out["totals"]["overruns"], 1)
        self.assertEqual(out["totals"]["threads_seen"], [4])


SCRIPTS = HERE.parent / "scripts"
TRAIN_JSON = HERE.parent / "pgo" / "train.json"

PGO_PROVE_STUB = """#!{py}
import json, os, sys
prof = os.environ.get("LLVM_PROFILE_FILE")
if prof and not os.environ.get("STUB_NO_PROFILE"):
    path = prof.replace("%p", str(os.getpid()))
    with open(path, "w") as fh:
        fh.write("raw-" + str(os.getpid()))
print(json.dumps({"found": True, "nodes": 5, "ms": 3}))
"""

# Prints a caller-chosen LLVM version; `merge -o OUT FILES...` concatenates.
PGO_PROFDATA_STUB = """#!{py}
import sys
if "--version" in sys.argv:
    print("LLVM (http://llvm.org/):")
    print("  LLVM version {ver}")
    sys.exit(0)
args = sys.argv[1:]
if args and args[0] == "merge":
    out = args[args.index("-o") + 1]
    files = args[args.index("-o") + 2:]
    with open(out, "w") as fh:
        for f in files:
            fh.write(open(f).read())
    sys.exit(0)
sys.exit(1)
"""


def rustc_llvm_version():
    out = subprocess.run(["rustc", "-vV"], capture_output=True, text=True,
                         check=True).stdout
    for line in out.splitlines():
        if line.startswith("LLVM version:"):
            return line.split(":", 1)[1].strip()
    raise AssertionError("rustc -vV has no LLVM version line")


class BuildBinPgoTests(unittest.TestCase):
    def _run(self, tmp, env_extra):
        env = dict(os.environ, BINS=tmp)
        env.pop("PGO_GENERATE", None)
        env.pop("PGO_USE", None)
        env.pop("RUSTFLAGS", None)
        env.update(env_extra)
        return subprocess.run(
            [str(SCRIPTS / "build_bin.sh"), "t", "worktree"],
            env=env, capture_output=True, text=True)

    def test_both_pgo_vars_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            use = Path(tmp) / "p.profdata"
            use.write_text("x")
            proc = self._run(tmp, {"PGO_GENERATE": str(Path(tmp) / "gen"),
                                   "PGO_USE": str(use)})
            self.assertEqual(proc.returncode, 2, proc.stderr)
            self.assertEqual(os.listdir(tmp), ["p.profdata"])

    def test_pgo_use_missing_file_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            proc = self._run(tmp, {"PGO_USE": str(Path(tmp) / "none")})
            self.assertEqual(proc.returncode, 2, proc.stderr)
            self.assertEqual(os.listdir(tmp), [])

    def test_rustflags_plus_pgo_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            use = Path(tmp) / "p.profdata"
            use.write_text("x")
            proc = self._run(tmp, {"PGO_USE": str(use),
                                   "RUSTFLAGS": "-Copt-level=2"})
            self.assertEqual(proc.returncode, 2, proc.stderr)
            self.assertEqual(os.listdir(tmp), ["p.profdata"])


class PgoTrainTests(unittest.TestCase):
    def _env(self, tmp, **extra):
        env = dict(os.environ)
        for k in ("LLVM_PROFDATA", "PGO_GEN_BIN", "PGO_TRAIN", "PGO_DIR",
                  "STUB_NO_PROFILE"):
            env.pop(k, None)
        env["BINS"] = str(Path(tmp) / "bins")
        env.update(extra)
        return env

    def _run(self, env, family="fam"):
        return subprocess.run(
            [str(SCRIPTS / "pgo_train.sh"), family, "worktree"],
            env=env, capture_output=True, text=True)

    def test_missing_llvm_profdata_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            proc = self._run(self._env(
                tmp, LLVM_PROFDATA=str(Path(tmp) / "none")))
            self.assertEqual(proc.returncode, 2, proc.stderr)

    def test_llvm_version_mismatch_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            profdata = stub(PGO_PROFDATA_STUB.replace("{ver}", "1.2.3"), tmp,
                            "llvm-profdata")
            proc = self._run(self._env(tmp, LLVM_PROFDATA=profdata))
            self.assertEqual(proc.returncode, 2, proc.stderr)

    def test_happy_path_merges_and_records(self):
        import hashlib
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(PGO_PROVE_STUB, tmp, "prove-stub")
            profdata = stub(
                PGO_PROFDATA_STUB.replace("{ver}", rustc_llvm_version()),
                tmp, "llvm-profdata")
            train = Path(tmp) / "train.json"
            train.write_text(json.dumps({
                "common": ["--json"],
                "runs": [{"id": "a", "fen": "F1", "args": []},
                         {"id": "b", "fen": "F2",
                          "args": ["--threads", "1"]}]}))
            pgo_dir = Path(tmp) / "pgo"
            env = self._env(tmp, LLVM_PROFDATA=profdata,
                            PGO_GEN_BIN=binary, PGO_TRAIN=str(train),
                            PGO_DIR=str(pgo_dir))
            proc = self._run(env)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            meta = json.loads((pgo_dir / "fam.json").read_text())
            self.assertEqual(meta["profraw_files"], 2)
            self.assertEqual(len(meta["runs"]), 2)
            prof = pgo_dir / "fam.profdata"
            self.assertEqual(meta["profdata_sha256"],
                             hashlib.sha256(prof.read_bytes()).hexdigest())
            self.assertEqual(meta["profdata_bytes"], prof.stat().st_size)
            for r in meta["runs"]:
                self.assertTrue(r["profraw_exists"], r)
                self.assertEqual(r["exit"], 0)

    def test_missing_profraw_fails_without_output(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(PGO_PROVE_STUB, tmp, "prove-stub")
            profdata = stub(
                PGO_PROFDATA_STUB.replace("{ver}", rustc_llvm_version()),
                tmp, "llvm-profdata")
            train = Path(tmp) / "train.json"
            train.write_text(json.dumps({
                "common": [], "runs": [{"id": "a", "fen": "F", "args": []}]}))
            pgo_dir = Path(tmp) / "pgo"
            env = self._env(tmp, LLVM_PROFDATA=profdata,
                            PGO_GEN_BIN=binary, PGO_TRAIN=str(train),
                            PGO_DIR=str(pgo_dir), STUB_NO_PROFILE="1")
            proc = self._run(env)
            self.assertEqual(proc.returncode, 1, proc.stderr)
            self.assertFalse((pgo_dir / "fam.json").exists())
            self.assertFalse((pgo_dir / "fam.profdata").exists())


class TrainJsonTests(unittest.TestCase):
    def test_cells_outside_sets_and_calibration(self):
        data = json.loads(TRAIN_JSON.read_text())
        runs_list = data["runs"]
        self.assertEqual(len(runs_list), 10)
        ids = [r["id"] for r in runs_list]
        self.assertEqual(ids, ["2a0443d446ee", "dd28b23a52e8",
                               "ac6ebb9faf3c", "ebb49629fe77",
                               "bcc5c3ebe435", "d5e2011583d9",
                               "2a0443d446ee", "dd28b23a52e8",
                               "ac6ebb9faf3c", "ebb49629fe77"])
        for r in runs_list[:6]:
            self.assertEqual(r["args"], ["--threads", "1"])
        for r in runs_list[6:8]:
            self.assertEqual(r["args"], ["--guide", "hand", "--threads", "1"])
        for r in runs_list[8:]:
            self.assertEqual(r["args"], [])
        # Every id is a real high200 cell with the pinned FEN.
        high200 = {}
        lines = (HERE / "high200.jsonl").read_text().splitlines()
        for i, line in enumerate(lines, 1):
            cell = json.loads(line)
            high200[cell["id"]] = (i, cell["fen"])
        set_ids = set()
        for path in (HERE / "sets").glob("*.json"):
            for cell in json.loads(path.read_text())["cells"]:
                set_ids.add(cell["id"])
        for r in runs_list:
            line_no, fen = high200[r["id"]]
            self.assertEqual(r["fen"], fen)
            self.assertNotIn(r["id"], set_ids)
            self.assertNotIn(line_no, run_bench.CALIBRATION_LINES)


SWEEP_STUB = """#!{py}
import hashlib, json, os, sys
log = os.environ.get("STUB_LOG")
if log:
    with open(log, "a") as fh:
        fh.write(json.dumps({"argv": sys.argv[1:],
                             "scale": os.environ.get("STUB_SCALE")}) + "\\n")
fen = sys.argv[2]
def arg(name, default=None):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default
seed = int(arg("--seed", "0"))
evals = int(arg("--evals", "0"))
h = int(hashlib.sha256(fen.encode()).hexdigest(), 16) % 100
scale = float(os.environ.get("STUB_SCALE", "1"))
need = int((1000 + h + seed) * scale)
if os.environ.get("STUB_FAIL"):
    print("stub failure", file=sys.stderr)
    sys.exit(1)
state = os.environ.get("STUB_STATE")
wall = os.environ.get("STUB_WALL") is not None
once = os.environ.get("STUB_WALL_ONCE") is not None
if once and state and not os.path.exists(state):
    open(state, "w").write("x")
    wall = True
found = True
child_evals = need
if wall:
    found = False
    child_evals = evals // 2
elif evals and need > evals:
    found = False
    child_evals = evals
row = {"found": found, "mate": 3, "nodes": 2 * child_evals,
       "child_evals": child_evals, "expansions": 5, "seed": seed,
       "memo_mb": 1, "ms": 7, "config": {"threads": 1}}
print("noise")
print(json.dumps(row))
"""


def fake_cgroup(directory, memory_max="max", anon=0, shmem=0):
    path = Path(directory) / "cgroup"
    path.mkdir(parents=True)
    (path / "memory.max").write_text(memory_max + "\n")
    (path / "memory.stat").write_text(f"anon {anon}\nshmem {shmem}\n")
    return str(path)


class SweepTests(unittest.TestCase):
    """sweep.py against a stub whose evals/nodes/found answer to the FEN,
    --seed, --evals and STUB_SCALE / STUB_WALL / STUB_FAIL."""

    def _argv(self, binary, out, *extra, seeds=("1",), cells=("a=FEN",),
              budget_max="100000", shared=("--json", "--threads", "1")):
        return ["--bin", binary, "--cells", *cells, "--seeds", *seeds,
                *extra, "--cpus", "5-7", "--budget-max", budget_max,
                "--out", str(out), "--", *shared]

    def _run(self, argv, **env):
        old = os.environ.copy()
        os.environ.update(env)
        try:
            return sweep.main(argv)
        finally:
            os.environ.clear()
            os.environ.update(old)

    def test_arm_budget_env_and_ratio(self):
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "log.jsonl"
            binary = stub(SWEEP_STUB, tmp)
            out = Path(tmp) / "out"
            rc = self._run(
                self._argv(binary, out,
                           "--arm", "half", "STUB_SCALE=0.5"),
                STUB_LOG=str(log))
            self.assertEqual(rc, 0)
            data = json.loads((out / "results.json").read_text())
            calls = [json.loads(l) for l in log.read_text().splitlines()]
            self.assertEqual(len(calls), 2)
            # The base runs first at budget-max, then the arm at
            # min(3 x base evals, max) with the arm's env.
            base_call, arm_call = calls
            self.assertEqual(base_call["argv"][-1], "100000")
            self.assertIsNone(base_call["scale"])
            base_evals = data["runs"][0]["child_evals"]
            self.assertEqual(arm_call["argv"][-1], str(3 * base_evals))
            self.assertEqual(arm_call["scale"], "0.5")
            self.assertEqual(
                data["ratios"]["half"]["a"]["1"],
                data["runs"][1]["nodes"] / data["runs"][0]["nodes"])

    def test_arm_lost_is_lost_in_ratios(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(SWEEP_STUB, tmp)
            out = Path(tmp) / "out"
            rc = self._run(
                self._argv(binary, out,
                           "--arm", "dear", "STUB_SCALE=10"))
            self.assertEqual(rc, 0)
            data = json.loads((out / "results.json").read_text())
            arm = [r for r in data["runs"] if r["arm"] == "dear"][0]
            self.assertEqual(arm["stop"], "lost")
            self.assertEqual(data["ratios"]["dear"]["a"]["1"], "lost")

    def test_wall_reruns_alone_once(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(SWEEP_STUB, tmp)
            out = Path(tmp) / "out"
            rc = self._run(
                self._argv(binary, out,
                           "--arm", "plain", "STUB_SCALE=1"),
                STUB_WALL_ONCE="1", STUB_STATE=str(Path(tmp) / "walled"))
            self.assertEqual(rc, 0)
            data = json.loads((out / "results.json").read_text())
            stops = [(r["arm"], r["attempt"], r["alone"], r["stop"])
                     for r in data["runs"]]
            self.assertIn(("base", 1, False, "wall"), stops)
            self.assertIn(("base", 2, True, "found"), stops)
            self.assertEqual(data["dropped"], [])

    def test_wall_twice_drops_pair_for_every_arm(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(SWEEP_STUB, tmp)
            out = Path(tmp) / "out"
            rc = self._run(
                self._argv(binary, out, "--arm", "noop", "STUB_SCALE=1",
                           cells=("a=FEN", "b=FEN2")),
                STUB_WALL="1")
            # STUB_WALL inherited makes every run wall, including base.
            self.assertEqual(rc, 0)
            data = json.loads((out / "results.json").read_text())
            drops = {(d["cell"], d["seed"], d["reason"])
                     for d in data["dropped"]}
            self.assertIn(("a", 1, "wall-twice (arm base)"), drops)
            self.assertIn(("b", 1, "wall-twice (arm base)"), drops)
            # The base never proved, so no arm ran.
            self.assertFalse(any(r["arm"] == "noop"
                                 for r in data["runs"]))
            self.assertTrue(all(r["excluded"] for r in data["runs"]))

    def test_arm_wall_twice_excludes_pair_and_earlier_rows(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(SWEEP_STUB, tmp)
            out = Path(tmp) / "out"
            rc = self._run(
                self._argv(binary, out,
                           "--arm", "waller", "STUB_WALL=1"))
            self.assertEqual(rc, 0)
            data = json.loads((out / "results.json").read_text())
            drops = data["dropped"]
            self.assertEqual(drops[0]["reason"], "wall-twice (arm waller)")
            arm_rows = [r for r in data["runs"] if r["arm"] == "waller"]
            self.assertEqual(len(arm_rows), 2)
            self.assertTrue(all(r["excluded"] for r in arm_rows))
            base = [r for r in data["runs"] if r["arm"] == "base"]
            self.assertTrue(all(r["excluded"] for r in base))
            self.assertIsNone(data["ratios"]["waller"]["a"]["1"])

    def test_base_censored_drops_pair_and_runs_no_arm(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(SWEEP_STUB, tmp)
            out = Path(tmp) / "out"
            rc = self._run(
                self._argv(binary, out, "--arm", "half", "STUB_SCALE=0.5",
                           budget_max="100"))
            self.assertEqual(rc, 0)
            data = json.loads((out / "results.json").read_text())
            self.assertEqual(data["dropped"][0]["reason"], "base-censored")
            self.assertFalse(any(r["arm"] == "half"
                                 for r in data["runs"]))

    def test_refuses_bad_invocations_before_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(SWEEP_STUB, tmp)
            out = Path(tmp) / "out"
            rc = self._run(
                self._argv(binary, out, "--arm", "x", "STUB_SCALE=2"),
                STUB_SCALE="1")
            self.assertEqual(rc, 2)
            rc = self._run(
                self._argv(binary, out, "--arm", "x", "NOVALUE"))
            self.assertEqual(rc, 2)
            rc = self._run(
                self._argv(binary, out, shared=("--json", "--seed", "9")))
            self.assertEqual(rc, 2)
            rc = self._run(
                self._argv(binary, out, "--arm", "base", "STUB_SCALE=2"))
            self.assertEqual(rc, 2)
            self.assertFalse((out / "results.json").exists())

    def test_positive_returncode_aborts_with_partial_results(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(SWEEP_STUB, tmp)
            out = Path(tmp) / "out"
            rc = self._run(self._argv(binary, out), STUB_FAIL="1")
            self.assertEqual(rc, 1)
            data = json.loads((out / "results.json").read_text())
            self.assertIn("runs", data)

    def test_workers_reads_cgroup(self):
        with tempfile.TemporaryDirectory() as tmp:
            cg = fake_cgroup(tmp, memory_max=str(8 * 1024 * 1024 * 1024),
                             anon=1024 * 1024 * 1024,
                             shmem=1024 * 1024 * 1024)
            self.assertEqual(sweep.workers([5, 6, 7], cg, 768, 1024), 3)
            small = fake_cgroup(Path(tmp) / "tight",
                                memory_max=str(1500 * 1024 * 1024))
            self.assertEqual(sweep.workers([5, 6, 7], small, 768, 1024), 0)
            cg = Path(tmp) / "unlimited"
            cg.mkdir()
            (cg / "memory.max").write_text("max\n")
            self.assertEqual(sweep.workers([5, 6, 7], str(cg), 768, 1024), 3)
            missing = Path(tmp) / "gone"
            self.assertEqual(
                sweep.workers([5, 6, 7], str(missing), 768, 1024), 3)

    def test_no_workers_exits_2(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(SWEEP_STUB, tmp)
            small = fake_cgroup(tmp, memory_max=str(1024 * 1024 * 1024))
            rc = self._run(
                self._argv(binary, Path(tmp) / "out",
                           "--cgroup", small))
            self.assertEqual(rc, 2)

    def test_parse_cpus(self):
        self.assertEqual(sweep.parse_cpus("1-7"), [1, 2, 3, 4, 5, 6, 7])
        self.assertEqual(sweep.parse_cpus("1,3,5"), [1, 3, 5])
        self.assertEqual(sweep.parse_cpus("0-1,5"), [0, 1, 5])

    def test_prove_env_merges_for_one_child(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = stub(SWEEP_STUB, tmp)
            plain = runs.prove(binary, "FEN", ["--json", "--evals", "0"])
            scaled = runs.prove(binary, "FEN", ["--json", "--evals", "0"],
                                env={"STUB_SCALE": "2"})
            self.assertEqual(scaled["child_evals"],
                             2 * plain["child_evals"])
            self.assertNotIn("STUB_SCALE", os.environ)


TUNE_PLAN1_GROUPS = {
    g: [c["id"] for c in json.loads(
        (TUNE_PLAN1 / "cells" / f"{g}.json").read_text())["cells"]]
    for g in ("S", "U")
}


class SweepScoreTests(unittest.TestCase):
    """sweep_score.py: plan 1's real sweeps reproduce verdict.json, plus
    synthetic results.json cases (lost, dropped, wall retry, groups)."""

    def _check_arms(self, got, want_arms):
        self.assertEqual(set(got["arms"]), set(want_arms))
        for arm, want in want_arms.items():
            a = got["arms"][arm]
            self.assertEqual(a["env"], want["env"])
            self.assertAlmostEqual(a["score"], want["score"], places=12)
            self.assertEqual(a["n"], want["n"])
            for g in ("S", "U"):
                self.assertAlmostEqual(a["groups"][g]["score"], want[g],
                                       places=12)
                self.assertEqual(a["groups"][g]["n"], want[f"n_{g}"])
            self.assertAlmostEqual(a["short"], want["short"], places=12)
            self.assertEqual(a["n_short"], want["n_short"])
            self.assertEqual(a["lost_cells"], want["lost_cells"])
            self.assertEqual(a["lost_short_cells"], want["lost_short_cells"])
            self.assertEqual(a["better"], want["better"])
            self.assertEqual(a["worse"], want["worse"])
            self.assertEqual(set(a["r"]), set(want["r"]))
            for pair, r in want["r"].items():
                self.assertAlmostEqual(a["r"][pair], r, places=12)

    def test_plan1_selection_matches_verdict(self):
        verdict = json.loads((TUNE_PLAN1 / "verdict.json").read_text())
        got = sweep_score.score(str(TUNE_PLAN1 / "selection"),
                                groups=TUNE_PLAN1_GROUPS)
        self._check_arms(got, verdict["selection"]["arms"])
        gate6 = verdict["selection"]["gate6"]
        self.assertEqual(got["validity"]["long_pairs"], gate6["long_pairs"])
        self.assertEqual(got["validity"]["long_pairs_dropped"],
                         gate6["long_pairs_dropped"])

    def test_plan1_confirmation_matches_verdict(self):
        verdict = json.loads((TUNE_PLAN1 / "verdict.json").read_text())
        got = sweep_score.score(str(TUNE_PLAN1 / "confirmation"),
                                long_from=str(TUNE_PLAN1 / "selection"),
                                groups=TUNE_PLAN1_GROUPS)
        self._check_arms(got, verdict["confirmation"]["arms"])
        gate6 = verdict["confirmation"]["gate6"]
        self.assertEqual(got["validity"]["long_pairs"], gate6["long_pairs"])
        self.assertEqual(got["validity"]["long_pairs_dropped"],
                         gate6["long_pairs_dropped"])

    def _write_synthetic(self, tmp):
        """A sweep dir: long cell L, short cell Sh, cell X absent from the
        --long-from base; arm 'armA' loses L:2, retries a wall on Sh:1,
        and the pair (L, 3) is dropped."""
        longref = Path(tmp) / "longref"
        swept = Path(tmp) / "swept"
        longref.mkdir()
        swept.mkdir()
        base_row = {"arm": "base", "mate": 3, "expansions": 5,
                    "stop": "found", "attempt": 1}
        longref_rows = [
            {**base_row, "cell": "L", "seed": 1, "nodes": 1000,
             "child_evals": 5_000_000},
            {**base_row, "cell": "Sh", "seed": 1, "nodes": 500,
             "child_evals": 100},
        ]
        (longref / "results.json").write_text(json.dumps(
            {"runs": longref_rows, "dropped": [], "cells": [], "seeds": [1],
             "arms": {}}))
        rows = []
        for cell, evals, nodes in (("L", 5_000_000, 1000),
                                   ("Sh", 100, 500), ("X", 50, 200)):
            for seed, (ce, n) in enumerate(
                    ((evals, nodes), (evals + 1_000_000, int(nodes * 1.2))),
                    start=1):
                rows.append({**base_row, "cell": cell, "seed": seed,
                             "nodes": n, "child_evals": ce})
        rows.append({**base_row, "cell": "L", "seed": 3, "nodes": 900,
                     "child_evals": 4_500_000, "stop": "wall",
                     "excluded": True, "alone": False})
        # Arm rows: L:1 found 0.8x, L:2 lost, L:3 excluded (pair dropped),
        # Sh:1 wall then found 0.8x, Sh:2 1.2x, X:1 0.5x, X:2 1.375x.
        arm = {"arm": "armA", "mate": 3, "expansions": 5}
        rows += [
            {**arm, "cell": "L", "seed": 1, "nodes": 800,
             "child_evals": 4_000_000, "stop": "found", "attempt": 1},
            {**arm, "cell": "L", "seed": 2, "stop": "lost", "attempt": 1},
            {**arm, "cell": "L", "seed": 3, "stop": "wall", "attempt": 1,
             "excluded": True, "alone": False},
            {**arm, "cell": "Sh", "seed": 1, "stop": "wall", "attempt": 1,
             "excluded": True, "alone": False},
            {**arm, "cell": "Sh", "seed": 1, "nodes": 400,
             "child_evals": 80, "stop": "found", "attempt": 2,
             "alone": True},
            {**arm, "cell": "Sh", "seed": 2, "nodes": 720,
             "child_evals": 240, "stop": "found", "attempt": 1},
            {**arm, "cell": "X", "seed": 1, "nodes": 100,
             "child_evals": 25, "stop": "found", "attempt": 1},
            {**arm, "cell": "X", "seed": 2, "nodes": 330,
             "child_evals": 66, "stop": "found", "attempt": 1},
        ]
        (swept / "results.json").write_text(json.dumps({
            "runs": rows,
            "dropped": [{"cell": "L", "seed": 3,
                         "reason": "wall-twice (arm armA)"}],
            "cells": [{"id": c} for c in ("L", "Sh", "X")],
            "seeds": [1, 2, 3],
            "arms": {"armA": {"TUNE_X": "1"}},
        }))
        return swept, longref

    def test_synthetic_lost_dropped_wall_and_unknown_length(self):
        with tempfile.TemporaryDirectory() as tmp:
            swept, longref = self._write_synthetic(tmp)
            got = sweep_score.score(str(swept), long_from=str(longref))
            a = got["arms"]["armA"]
            self.assertEqual(got["long_cells"]["all"], ["L"])
            self.assertEqual(got["unknown_length"], ["X"])
            self.assertEqual(got["validity"]["long_pairs"], 3)
            self.assertEqual(got["validity"]["long_pairs_dropped"], 1)
            self.assertEqual(got["validity"]["dropped"], [["L", 3]])
            # Long r's: 800/1000 = 0.8 and lost = 3.0.
            self.assertAlmostEqual(a["score"], 1.5491933384829668,
                                   places=12)
            self.assertEqual(a["n"], 2)
            self.assertEqual(a["lost_runs"], {"long": 1, "short": 0})
            self.assertEqual(a["lost_cells"], ["L"])
            self.assertEqual(a["lost_short_cells"], [])
            self.assertEqual(a["better"], 1)
            self.assertEqual(a["worse"], 1)
            # Short r's: Sh 0.8 (attempt 2 counted) and 1.2, X 0.5 and
            # 330/240 = 1.375.
            self.assertAlmostEqual(a["short"], 0.9013344775740003,
                                   places=12)
            self.assertEqual(a["n_short"], 4)
            self.assertAlmostEqual(a["r"]["Sh:1"], 0.8, places=12)
            self.assertAlmostEqual(a["r"]["X:2"], 1.375, places=12)

    def test_cell_in_no_group_exits_2(self):
        with tempfile.TemporaryDirectory() as tmp:
            swept, _ = self._write_synthetic(tmp)
            group = Path(tmp) / "g.json"
            group.write_text(json.dumps({"cells": [{"id": "L"},
                                                   {"id": "Sh"}]}))
            rc = sweep_score.main([str(swept), "--group", f"G={group}"])
            self.assertEqual(rc, 2)

    def test_main_writes_out_json(self):
        with tempfile.TemporaryDirectory() as tmp:
            swept, longref = self._write_synthetic(tmp)
            out = Path(tmp) / "score.json"
            rc = sweep_score.main([str(swept), "--long-from", str(longref),
                                   "--out", str(out)])
            self.assertEqual(rc, 0)
            got = json.loads(out.read_text())
            self.assertAlmostEqual(got["arms"]["armA"]["score"],
                                   1.5491933384829668, places=12)
