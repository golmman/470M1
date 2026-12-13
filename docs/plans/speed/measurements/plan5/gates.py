#!/usr/bin/env python3
"""Plan 5 gates from the recorded files; no new runs. One-off."""
from __future__ import annotations

import hashlib
import json
import subprocess
import sys
from pathlib import Path

M = Path(__file__).resolve().parent
load = lambda p: json.loads((M / p).read_text())
sha = lambda p: hashlib.sha256(Path(p).read_bytes()).hexdigest()

pre = load("builds/preflight.json")
rel = load("builds/release.json")
probe = load("builds/probe.json")
proofs = load("proofs.json")
census = load("census/census.json")
proto = load("census/prototype.json")
wish = Path("docs/plans/movegen/wishlist4.md").read_text()

g = {}
g["gate1"] = {
    "test_full_rc": pre["test_full_rc"],
    "identity_release": f'{pre["identity"]["release_matched"]}/{pre["identity"]["release_total"]}',
    "identity_probe": f'{pre["identity"]["probe_matched"]}/{pre["identity"]["probe_total"]}',
    "proofs_all_accepted": proofs["all_accepted"],
    "proofs_all_bytes_equal": proofs["all_bytes_equal"],
}
g["gate1"]["pass"] = (
    pre["test_full_rc"] == 0
    and pre["identity"]["release_matched"] == pre["identity"]["release_total"] == 48
    and pre["identity"]["probe_matched"] == pre["identity"]["probe_total"] == 48
    and proofs["all_accepted"] and proofs["all_bytes_equal"]
)

g["gate2"] = {
    "counters_equal": proofs["all_counters_equal"],
    "bytes_equal": proofs["all_bytes_equal"],
    "cells": sorted(proofs["cells"]),
}
g["gate2"]["pass"] = proofs["all_counters_equal"] and proofs["all_bytes_equal"]

g["gate3"] = {
    "release_digest": rel["binary_sha256"],
    "expected_digest": rel["expected_sha256"],
    "release_warnings": rel["mismatch_warnings"],
    "profile_sha256": rel["profile_sha256"],
    "probe_counters_identical": probe["counters_identical"],
    "probe_mismatch_warnings": probe["mismatch_warnings"],
    "probe_wall_ratio": probe["wall_ratio_to_release"],
    "wall_gate": probe["wall_gate"]["pass"],
    "fallback": probe["wall_gate"]["note"],
}
g["gate3"]["pass"] = (
    rel["binary_sha256"] == rel["expected_sha256"]
    and rel["mismatch_warnings"] == 0
    and rel["profile_sha256"].startswith("52cd23a5")
    and probe["counters_identical"]
    and probe["mismatch_warnings"] == 0
    and (probe["wall_gate"]["pass"] or "symbol-only" in probe["wall_gate"]["note"])
)

g["gate4"] = {
    "reproduce_within_1pct": census["reproduce_within_1pct"],
    "castling_rights_after": census["aggregate"][0]["castling_rights_after"],
    "child_effect_with_occupancy": census["aggregate"][0]["child_effect_with_occupancy"],
}
g["gate4"]["pass"] = (
    census["reproduce_within_1pct"]
    and g["gate4"]["castling_rights_after"]["instructions_per_call"] is not None
    and g["gate4"]["child_effect_with_occupancy"]["instructions_per_call"] is not None
)

g["gate5"] = {
    "one_item": wish.count("## W11") == 1,
    "has_measured_cost": "18.32" in wish and "13.26" in wish,
    "has_target": "≤ 16" in wish and "≤ 31" in wish,
    "says_request_not_plan": "request list, not a plan" in wish,
    "prototype_delta_pct": proto["delta_pct"]["effect_plus_rights"],
}
g["gate5"]["pass"] = all(g["gate5"][k] for k in (
    "one_item", "has_measured_cost", "has_target", "says_request_not_plan"))

outside = subprocess.run(
    ["git", "diff", "--name-only", "HEAD", "--", ".", ":!docs"],
    capture_output=True, text=True).stdout.split()
g["gate6"] = {
    "diff_outside_docs": outside,
    "pgo_profdata_sha256": sha("pgo/aarch64.profdata"),
    "pgo_json_sha256": sha("pgo/aarch64.json"),
    "ledger_row": False,
    "wishlist": "docs/plans/movegen/wishlist4.md",
}
g["gate6"]["pass"] = (
    not outside
    and g["gate6"]["pgo_profdata_sha256"].startswith("52cd23a5")
    and g["gate6"]["pgo_json_sha256"].startswith("3f281d26")
)

g["all_pass"] = all(g[k]["pass"] for k in
                    ("gate1", "gate2", "gate3", "gate4", "gate5", "gate6"))
(M / "gates.json").write_text(json.dumps(g, indent=2) + "\n")
print(json.dumps(g, indent=2))
sys.exit(0 if g["all_pass"] else 1)
