#!/usr/bin/env python3
"""Tests for the bench driver's selection, split, digest gates and commands.

Run by `make test`: `python3 -m unittest discover -s bench -p 'test_*.py'`.
No oracle, network or tablebase is needed.
"""

from __future__ import annotations

import contextlib
import io
import json
import shutil
import stat
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parent))
import decompose  # noqa: E402
import run_bench as bench  # noqa: E402


def options(**overrides):
    values = dict(
        mode="select",
        side="both",
        provari="/bin/true",
        bin="/bin/true",
        baseline_bin=None,
        set=None,
        set_out=None,
        column="matched-v1",
        out=None,
        seconds=10.0,
        memory=192,
        repeats=3,
        cell_repeats=None,
        guide="model",
        candidate_guide="hand",
        candidate_model=None,
        candidate_network=None,
        threads=1,
        tablebases=None,
        network=None,
        model=None,
        seed=0,
        candidate_seed=0,
        candidate_evals=None,
        candidate_threads=None,
        cpu=None,
        candidate_grade=False,
        candidate_bundled=False,
        candidate_defaults=False,
        claim=False,
        expect_set_sha256=None,
        expect_provari_sha256=None,
        expect_candidate_sha256=None,
    )
    values.update(overrides)
    return SimpleNamespace(**values)


class FakeRunner:
    """Found runs per cell: fast 1/1, slow 2/3, failure 2 failures out."""

    def __init__(self) -> None:
        self.calls: dict[str, int] = {}

    def reference(self, fen: str) -> list[str]:
        return [fen]

    def run(self, command: list[str]) -> dict:
        cell = command[0]
        self.calls[cell] = self.calls.get(cell, 0) + 1
        attempt = self.calls[cell]
        if cell == "slow":
            found = attempt <= 2
            wall = 9.5 if attempt == 1 else 2.0
        else:
            found = cell == "fast"
            wall = 1.0
        return {"wall_s": wall, "found": found, "mate": 4 if found else None,
                "nodes": 1, "child_evals": 1, "expansions": 1, "ms": 1,
                "error": None}


class BenchTests(unittest.TestCase):
    def test_selection_retry(self) -> None:
        cells = {"fast": "fast", "slow": "slow", "fail": "fail"}
        runner = FakeRunner()
        with tempfile.TemporaryDirectory() as tmp:
            o = options(out=str(Path(tmp) / "select"),
                        set_out=str(Path(tmp) / "set.json"))
            with contextlib.redirect_stdout(io.StringIO()):
                bench.mode_select(o, runner, cells, set(), {})
            selection = json.loads((Path(o.out) / "selection.json").read_text())
            attempts = {}
            for row in selection["attempts"]:
                attempts[row["id"]] = attempts.get(row["id"], 0) + 1
            self.assertEqual(attempts, {"fast": 1, "slow": 2, "fail": 2})
            self.assertEqual(selection["members"], ["fast", "slow"])

    def test_held_out_is_every_fifth(self) -> None:
        cells = {f"c{index}": f"fen-{index}" for index in range(10)}
        with tempfile.TemporaryDirectory() as tmp:
            o = options(set_out=str(Path(tmp) / "set.json"))
            data = bench.write_set(Path(o.set_out), "matched-v1",
                                   list(cells), o, cells)
            self.assertEqual(data["held_out"], ["c4", "c9"])
            self.assertEqual(data["strong"],
                             ["c0", "c1", "c2", "c3", "c5", "c6", "c7", "c8"])
            self.assertEqual(
                [cell["id"] for cell in bench.cells_for(data, cells, "held-out")],
                ["c4", "c9"])

    def test_digest_gates(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "data"
            path.write_bytes(b"not the pinned data")
            with self.assertRaises(SystemExit):
                bench.gate(path, bench.CORPUS_SHA256, "corpus-v1")
            with self.assertRaises(SystemExit):
                bench.gate(path, bench.HIGH200_SHA256, "high200")
            with self.assertRaises(SystemExit):
                bench.gate(path, bench.NETWORK_SHA256, "network")
            with self.assertRaises(SystemExit):
                bench.gate(path, bench.MODEL_SHA256, "model")

            # A set whose corpus digest is not the pinned one is refused.
            set_path = Path(tmp) / "set.json"
            set_path.write_text(json.dumps({
                "corpus_sha256": "0" * 64,
                "high200_sha256": bench.HIGH200_SHA256,
                "members": ["core"], "strong": ["core"], "held_out": [],
                "kind": "guard",
            }))
            with self.assertRaises(SystemExit):
                bench.load_set(set_path, {"core": "fen"}, set(), options())

            for field in ("candidate_network", "candidate_model"):
                o = options(**{field: str(path)})
                with self.assertRaises(SystemExit):
                    bench.data_digests(o)

    def test_reference_command_shape_threads_and_tablebases(self) -> None:
        o = options(guide="model", threads=4,
                    tablebases="/tmp/470M1-oracle/tablebases/3-4-5")
        command = bench.Runner(o).reference("8/8/8/8/8/8/8/K6k w - - 0 1")
        self.assertEqual(command[command.index("--threads") + 1], "4")
        self.assertEqual(command[command.index("--tablebases") + 1],
                         "/tmp/470M1-oracle/tablebases/3-4-5")
        self.assertEqual(command[command.index("--guide") + 1], "model")
        # One thread is the reference default: the flag is not passed.
        one = bench.Runner(options(guide="model", threads=1,
                                   tablebases=None)).reference(
            "8/8/8/8/8/8/8/K6k w - - 0 1")
        self.assertNotIn("--threads", one)
        self.assertNotIn("--tablebases", one)

    def test_candidate_threads_flag_and_record(self) -> None:
        # --candidate-threads adds --threads to the candidate argv only, and
        # is recorded like the other candidate options.
        o = options(candidate_threads=4)
        command = bench.Runner(o).candidate("8/8/8/8/8/8/8/K6k w - - 0 1")
        self.assertEqual(command[command.index("--threads") + 1], "4")
        self.assertEqual(bench.env_record(o, {})["candidate_threads"], 4)
        # Absent: no flag, recorded as null.
        o = options()
        command = bench.Runner(o).candidate("8/8/8/8/8/8/8/K6k w - - 0 1")
        self.assertNotIn("--threads", command)
        self.assertIsNone(bench.env_record(o, {})["candidate_threads"])

    def test_set_digest_gate(self) -> None:
        # Every pre-registered set is pinned by digest; an edited copy is
        # refused before its fields are read.
        with tempfile.TemporaryDirectory() as tmp:
            for name in bench.SET_SHA256:
                path = Path(tmp) / name
                path.write_text("{}\n")
                with self.assertRaises(SystemExit):
                    bench.load_set(path, {"core": "fen"}, set(), options())

    def test_candidate_command_shape(self) -> None:
        o = options(candidate_guide="model",
                    candidate_model="data/model.json",
                    candidate_network="data/network.nnue",
                    candidate_evals=1000)
        command = bench.Runner(o).candidate("8/8/8/8/8/8/8/K6k w - - 0 1")
        self.assertEqual(command[0], "/bin/true")
        self.assertIn("--guide", command)
        self.assertEqual(command[command.index("--guide") + 1], "model")
        self.assertEqual(command[command.index("--model") + 1],
                         "data/model.json")
        self.assertEqual(command[command.index("--network") + 1],
                         "data/network.nnue")
        self.assertEqual(command[command.index("--evals") + 1], "1000")
        self.assertNotIn("--grade", command)
        # Digests are gated out of band; a timed candidate run never hashes.
        self.assertIn("--json", command)
        self.assertNotIn("--data-digest", command)

    def test_candidate_grade_only_on_the_candidate(self) -> None:
        o = options(candidate_guide="model", candidate_grade=True,
                    candidate_model="data/model.json",
                    candidate_network="data/network.nnue")
        runner = bench.Runner(o)
        candidate = runner.candidate("8/8/8/8/8/8/8/K6k w - - 0 1")
        self.assertEqual(candidate[-1], "--grade")
        baseline = runner.candidate("8/8/8/8/8/8/8/K6k w - - 0 1",
                                    bin="/tmp/old", graded=False)
        self.assertNotIn("--grade", baseline)

    def test_bundled_candidate_names_no_data(self) -> None:
        o = options(candidate_guide="model", candidate_bundled=True)
        command = bench.Runner(o).candidate("8/8/8/8/8/8/8/K6k w - - 0 1")
        self.assertNotIn("--model", command)
        self.assertNotIn("--network", command)
        self.assertIn("--guide", command)

    def test_candidate_defaults_shape(self) -> None:
        # A product row runs the binary as a user does: no guide, seed,
        # model or network flag; the bundled data is compiled in.
        o = options(candidate_bundled=True, candidate_defaults=True,
                    candidate_grade=True)
        command = bench.Runner(o).candidate("8/8/8/8/8/8/8/K6k w - - 0 1")
        for flag in ("--guide", "--seed", "--model", "--network", "--grade"):
            self.assertNotIn(flag, command)
        self.assertIn("--json", command)
        self.assertEqual(command[0], "/bin/true")

        # The defaults need the embedded data: a file-mode candidate would
        # read paths the default must not name.
        with self.assertRaises(SystemExit):
            bench.check_gates(options(candidate_defaults=True))

    def test_effective_threads(self) -> None:
        rows = [{"side": "cand", "config_threads": 4},
                {"side": "cand", "config_threads": 4}]
        self.assertEqual(bench.effective_threads(rows, 4), [4])
        rows[1]["config_threads"] = 2
        with self.assertRaises(SystemExit):
            bench.effective_threads(rows, None)
        rows = [{"side": "cand", "config_threads": 4}]
        with self.assertRaises(SystemExit):
            bench.effective_threads(rows, 1)
        rows = [{"side": "cand", "config_threads": None}]
        with self.assertRaises(SystemExit):
            bench.effective_threads(rows, None)
        rows = [{"side": "ref", "config_threads": None}]
        self.assertEqual(bench.effective_threads(rows, None), [])

    def test_runner_run_reads_config_threads(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "stub"
            path.write_text(
                f"#!{sys.executable}\n"
                "import json\n"
                "print(json.dumps({'found': True, 'mate': 3,"
                " 'config': {'threads': 4}}))\n")
            path.chmod(path.stat().st_mode | stat.S_IXUSR)
            row = bench.Runner(options()).run([str(path), "prove", "FEN"])
            self.assertEqual(row["config_threads"], 4)
            self.assertTrue(row["found"])
            self.assertIsNone(row["cpu"])

    def test_runner_pins_every_run_when_asked(self) -> None:
        if not shutil.which("taskset"):
            self.skipTest("taskset is not installed")
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "stub"
            path.write_text(
                f"#!{sys.executable}\n"
                "import json\n"
                "print(json.dumps({'found': True, 'mate': 3,"
                " 'config': {'threads': 1}}))\n")
            path.chmod(path.stat().st_mode | stat.S_IXUSR)
            row = bench.Runner(options(cpu="4")).run(
                [str(path), "prove", "FEN"])
            self.assertEqual(row["cpu"], "4")
            self.assertEqual(row["command"][:3], ["taskset", "-c", "4"])

    def test_split_choice(self) -> None:
        data = {"members": ["a", "b"], "strong": ["a"], "held_out": ["b"]}
        cells = {"a": "fen-a", "b": "fen-b"}
        self.assertEqual(bench.cells_for(data, cells, "strong"),
                         [{"id": "a", "fen": "fen-a"}])
        self.assertEqual(bench.cells_for(data, cells, "held-out"),
                         [{"id": "b", "fen": "fen-b"}])


class CellRepeatsTests(unittest.TestCase):
    """--cell-repeats ID=N gives one cell of a row its own repeat count."""

    def _row(self, side, found):
        return {"id": "x", "side": side, "repeat": 1, "found": found,
                "wall_s": 1.0, "ms": 1000, "nodes": 100, "mate": 3,
                "child_evals": 1, "expansions": 1}

    def test_factor_rows_uses_the_cells_own_count(self) -> None:
        rows = [self._row("ref", True) for _ in range(2)]
        rows += [self._row("cand", True) for _ in range(2)]
        summary = bench.factor_rows(rows, 3, 10.0, {"x": "fen"},
                                    cell_repeats={"x": 2})
        self.assertEqual(summary["x"]["status"], "claimed")
        summary = bench.factor_rows(rows, 3, 10.0, {"x": "fen"})
        self.assertEqual(summary["x"]["status"], "censored")

    def test_parse_cell_repeats_failures(self) -> None:
        with self.assertRaises(SystemExit):
            bench.parse_cell_repeats(["z=2"], ["x", "y"])
        with self.assertRaises(SystemExit):
            bench.parse_cell_repeats(["x=0"], ["x", "y"])
        with self.assertRaises(SystemExit):
            bench.parse_cell_repeats(["x=2", "x=3"], ["x", "y"])
        with self.assertRaises(SystemExit):
            bench.parse_cell_repeats(["x"], ["x", "y"])
        self.assertIsNone(bench.parse_cell_repeats(None, ["x"]))
        self.assertIsNone(bench.parse_cell_repeats([], ["x"]))
        self.assertEqual(bench.parse_cell_repeats(["x=2", "y=4"], ["x", "y"]),
                         {"x": 2, "y": 4})

    def _stub(self, tmp) -> str:
        path = Path(tmp) / "stub"
        # The measured wall is the child process's, so the stub must sleep:
        # Python's own startup (12-28 ms) is a 20%+ spread and marks both
        # cells unstable (plan 2 step 0).
        path.write_text(
            f"#!{sys.executable}\n"
            "import json, time\n"
            "time.sleep(0.2)\n"
            "print(json.dumps({'found': True, 'mate': 3, 'nodes': 5,"
            " 'child_evals': 5, 'expansions': 5, 'ms': 200,"
            " 'config': {'threads': 1}}))\n")
        path.chmod(path.stat().st_mode | stat.S_IXUSR)
        return str(path)

    def _run_row(self, tmp, cell_repeats):
        stub = self._stub(tmp)
        cells = {"x": "fen-x", "y": "fen-y"}
        set_path = Path(tmp) / f"set-{cell_repeats is not None}.json"
        o = options(mode="row", side="cand", bin=stub, baseline_bin=stub,
                    set=str(set_path), split="strong",
                    out=str(Path(tmp) / "row"),
                    repeats=3, cell_repeats=cell_repeats,
                    candidate_threads=1)
        bench.write_set(set_path, "test", ["x", "y"], o, cells)
        with contextlib.redirect_stdout(io.StringIO()):
            bench.mode_row(o, bench.Runner(o), cells, set(), {})
        return Path(o.out)

    def test_row_cell_repeats(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out = self._run_row(tmp, ["x=2"])
            results = json.loads((out / "results.json").read_text())
            counts = {}
            for row in results["rows"]:
                key = (row["id"], row["side"])
                counts[key] = counts.get(key, 0) + 1
            self.assertEqual(counts, {("x", "base"): 2, ("x", "cand"): 2,
                                      ("y", "base"): 3, ("y", "cand"): 3})
            self.assertEqual(results["cell_repeats"], {"x": 2})
            env = json.loads((out / "env.json").read_text())
            self.assertEqual(env["cell_repeats"], {"x": 2})
            summary = json.loads((out / "summary.json").read_text())
            self.assertEqual(summary["claimed"], ["x", "y"])
            readme = (out / "README.md").read_text()
            self.assertIn("- Cell repeats (override --repeats): `x=2`",
                          readme)

    def test_row_without_cell_repeats_is_unchanged(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out = self._run_row(tmp, None)
            results = json.loads((out / "results.json").read_text())
            self.assertNotIn("cell_repeats", results)
            env = json.loads((out / "env.json").read_text())
            self.assertNotIn("cell_repeats", env)
            readme = (out / "README.md").read_text()
            self.assertNotIn("Cell repeats", readme)


class BandsTests(unittest.TestCase):
    """write_outputs books decompose.split's bands into a two-sided row."""

    def _write(self, tmp, rows, summary):
        out = Path(tmp) / "row"
        out.mkdir()
        o = options(out=str(out))
        env = {"provari_version": "ref", "provari_sha256": "r" * 64,
               "candidate_sha256": "c" * 64}
        with contextlib.redirect_stdout(io.StringIO()) as printed:
            bench.write_outputs(out, o, rows, summary, env, {})
        return out, printed.getvalue()

    def test_write_outputs_records_bands(self):
        rows = [
            {"id": "x", "side": "ref", "repeat": 1, "found": True,
             "wall_s": 0.6, "ms": 500, "nodes": 100,
             "mate": 3, "child_evals": None, "expansions": 1},
            {"id": "x", "side": "cand", "repeat": 1, "found": True,
             "wall_s": 1.2, "ms": 1000, "nodes": 200,
             "mate": 3, "child_evals": 1, "expansions": 1},
        ]
        summary = bench.summarize(
            bench.factor_rows(rows, 1, 10.0, {"x": "fen"}), 10.0)
        expected = decompose._round(
            decompose.split(summary, {"rows": rows})["bands"])
        with tempfile.TemporaryDirectory() as tmp:
            out, printed = self._write(tmp, rows, summary)
            written = json.loads((out / "summary.json").read_text())
            self.assertEqual(written["bands"], expected)
            readme = (out / "README.md").read_text()
            self.assertIn(
                f"long W `{expected['long']['W']}` "
                f"({expected['long']['count']} cells)", readme)
            self.assertIn("Bands (bench/decompose.py)", readme)
            self.assertIn('"bands"', printed)

    def test_single_side_row_has_no_bands(self):
        rows = [
            {"id": "x", "side": "cand", "repeat": 1, "found": True,
             "wall_s": 0.6, "ms": 500, "nodes": 100, "mate": 3},
        ]
        summary = bench.summarize_single(rows, "cand", 10.0, {"x": "fen"})
        with tempfile.TemporaryDirectory() as tmp:
            out, printed = self._write(tmp, rows, summary)
            written = json.loads((out / "summary.json").read_text())
            self.assertNotIn("bands", written)
            self.assertNotIn("Bands", (out / "README.md").read_text())


if __name__ == "__main__":
    unittest.main()
