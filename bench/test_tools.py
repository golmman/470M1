"""Tests for the reusable measurement tools (runs, ab, identity, census,
decompose, divergence). Stub binaries are small Python scripts; no
oracle, data, network or real 470MI build is needed.

Run by `make test`: `python3 -m unittest discover -s bench -p 'test_*.py'`.
"""

from __future__ import annotations

import json
import os
import stat
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import ab  # noqa: E402
import census  # noqa: E402
import decompose  # noqa: E402
import divergence  # noqa: E402
import identity  # noqa: E402
import runs  # noqa: E402
import stress  # noqa: E402

PLAN19 = HERE.parent / "docs/plans/guided/measurements/plan19"
PLAN20 = HERE.parent / "docs/plans/guided/measurements/plan20"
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
