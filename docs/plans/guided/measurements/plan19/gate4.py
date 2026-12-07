#!/usr/bin/env python3
"""Gate 4: the trees are plan 16's, cell for cell.

Plan 16's `goal-strong` candidate rows and its `guard` row recorded `nodes`,
`child_evals` and `mate` for every cell it completed. The same source must
give the same tree here; a mismatch is a determinism defect, never a
re-baseline. `1051b3d28a27` was censored in plan 16 and is listed separately.
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
PLAN16 = HERE.parent / "plan16"


def cand_rows(summary: Path) -> dict:
    out = {}
    for cell in json.loads(summary.read_text())["cells"]:
        cand = cell.get("cand") or {}
        if cand.get("found"):
            out[cell["id"]] = {
                "mate": cand.get("mate"),
                "nodes": cand.get("nodes"),
                "child_evals": cand.get("child_evals"),
            }
    return out


plan16 = cand_rows(PLAN16 / "goal-strong" / "summary.json")
plan16_held = cand_rows(PLAN16 / "goal-held-out" / "summary.json")
plan16_guard = cand_rows(PLAN16 / "guard" / "summary.json")

result = {}
for name, row in (("goal-strong", "goal-strong"), ("goal-held-out", "goal-held-out"),
                  ("matched-strong", "matched-strong"), ("guard", "guard")):
    summary = json.loads((HERE / row / "summary.json").read_text())
    reference = {"guard": plan16_guard, "goal-held-out": plan16_held}.get(
        name, plan16)
    rows = {}
    for cell in summary["cells"]:
        cand = cell.get("cand") or {}
        if not cand.get("found"):
            continue
        got = {"mate": cand.get("mate"), "nodes": cand.get("nodes"),
               "child_evals": cand.get("child_evals")}
        want = reference.get(cell["id"])
        if want is None:
            rows[cell["id"]] = {"got": got, "plan16": None,
                                "match": None, "note": "not completed in plan 16"}
        else:
            rows[cell["id"]] = {"got": got, "plan16": want,
                                "match": got == want}
    result[name] = {
        "completed": len(rows),
        "compared": sum(1 for r in rows.values() if r["match"] is not None),
        "mismatches": [cid for cid, r in rows.items() if r["match"] is False],
        "not_in_plan16": [cid for cid, r in rows.items() if r["match"] is None],
        "cells": rows,
    }

(HERE / "gate4.json").write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps({k: {kk: vv for kk, vv in v.items() if kk != "cells"}
                  for k, v in result.items()}, indent=2))
