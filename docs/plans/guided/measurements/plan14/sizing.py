#!/usr/bin/env python3
"""Plan 14 sizing: the memory plan at four caps and the x86-census check.

The split arithmetic mirrors `dfpn::memory::split`, `proofs_needed` and
`plan`; the census reads one 10 s default run per wall cell and reports the
memo's effective expansions-per-distinct-position ratio. Writes `hits.json`
and `sizing.json`.
"""

import json
import math
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
CAND = Path("/tmp/470M1-plan14/candidate/target/release/470MI")
CELLS = {c["id"]: c["fen"]
         for c in json.loads((HERE / "cells-four.json").read_text())["cells"]}
AUTO = 32
MOST_ONE = (2**63 - 1) >> 20


def floor_power_of_two(number: int) -> int:
    return 0 if number == 0 else 1 << (number.bit_length() - 1)


def split(memory: int, needed: int) -> tuple[int, int]:
    third = memory * 2 // 3
    table = 0 if third == 0 else min(1 << (third.bit_length() - 1), MOST_ONE)
    proofs = min(needed, memory - memory // 4)
    proofs = max(proofs, memory - table)
    proofs = min(proofs, MOST_ONE)
    return min(memory - proofs, MOST_ONE), proofs


def proofs_needed(seconds: float | None) -> int:
    return 0 if seconds is None else math.ceil(seconds * 1.5)


def plan(memory: int, needed: int) -> dict:
    table, proofs = split(memory, needed)
    room = max(0, proofs - 1)
    memo = floor_power_of_two(min(max(0, proofs - needed), AUTO))
    memo = min(memo, floor_power_of_two(room)) if room else 0
    return {
        "needed_mb": needed,
        "table_mb": table,
        "proofs_mb": proofs - memo,
        "memo_mb": memo,
        "memo_entries": memo * (1 << 20) // 16,
        "total_mb": table + proofs,
        "proofs_supplied": proofs - memo >= needed,
    }


def census() -> dict:
    hits = {}
    for cid, fen in CELLS.items():
        command = [str(CAND), "prove", fen, "--seconds", "10", "--memory",
                   "192", "--json"]
        done = subprocess.run(command, capture_output=True, text=True, check=True)
        result = json.loads([line for line in done.stdout.splitlines()
                             if line.strip().startswith("{")][-1])
        distinct = result["memo_lookups"] - result["memo_hits"]
        hits[cid] = {
            "found": result["found"],
            "mate": result["mate"],
            "expansions": result["expansions"],
            "memo_mb": result["memo_mb"],
            "memo_hits": result["memo_hits"],
            "memo_lookups": result["memo_lookups"],
            "distinct_lower_bound": distinct,
            "effective_ratio": (result["memo_lookups"] / distinct
                                if distinct else None),
        }
        print(cid, hits[cid], flush=True)
    (HERE / "hits.json").write_text(json.dumps(hits, indent=2) + "\n")
    return hits


def main() -> None:
    hits = census()
    sizing = {
        "memory_mb": 192,
        "auto_cap_mb": AUTO,
        "formula": "plan = split(192, ceil(1.5 s)); memo = pow2floor(min(proofs-needed, 32)); proofs -= memo",
        "caps": {("unbounded" if seconds is None else f"{seconds}s"):
                 plan(192, proofs_needed(seconds))
                 for seconds in (10, 30, 60, None)},
        "census": hits,
        "census_reading": "effective expansions per distinct position, from "
                          "memo_lookups/(memo_lookups-memo_hits); a "
                          "direct-mapped miss caused by eviction would make "
                          "this a lower bound. 32 MB is 2.1M entries, above "
                          "the expansions of these searches.",
    }
    (HERE / "sizing.json").write_text(json.dumps(sizing, indent=2) + "\n")
    print(json.dumps(sizing["caps"], indent=2))


if __name__ == "__main__":
    main()
