#!/usr/bin/env python3
"""Plan 7 V5 probe: re-expansion census and direct-mapped child-cache simulation.

One-off for plan 7 (PD22): no standing tool counts re-expansions or simulates
child-template caches. Reads the scratch probe binary's expansion sequence
(`<id>.bin`: little-endian u64 hash, u32 counter, u32 scored moves, u32 plain
moves per expansion) and writes the census, move-count distribution, template
bytes, and simulated hit rates for 1, 2, 4 MB direct-mapped caches with a fixed
slot capacity. Scratch probe code is not part of the product.
"""
from __future__ import annotations

import argparse
import json
import math
import struct
from collections import Counter
from pathlib import Path

REC = struct.Struct("<QIII")
HEADER = 16          # hash u64, len/plain u16 u16, flags u32
MOVE_BYTES = 12      # effect hash u64, move bits u16, pure facts u16
CAPS = [24, 32, 40, 48, 64, 96]
SIZES_MB = [1, 2, 4]


def prev_pow2(n: int) -> int:
    if n <= 0:
        return 0
    return 1 << (n.bit_length() - 1)


def slot_bytes(cap: int) -> int:
    return HEADER + MOVE_BYTES * cap


def simulate(seq, cap, mb):
    slot = slot_bytes(cap)
    slots = prev_pow2((mb << 20) // slot)
    if slots == 0:
        return {"mb": mb, "cap": cap, "slot_bytes": slot, "slots": 0,
                "hits": 0, "lookups": 0, "misses": 0,
                "reexp_hits": 0, "overall_hit_rate": 0.0}
    mask = slots - 1
    table = [None] * slots
    seen = set()
    hits = lookups = reexp_hits = 0
    for h, counter, scored, plain in seq:
        if h == 0:
            continue
        lookup = True
        idx = h & mask
        lookups += 1
        first = h not in seen
        if table[idx] == h:
            hits += 1
            if not first:
                reexp_hits += 1
        else:
            if scored <= cap:
                table[idx] = h
        seen.add(h)
    reexp = sum(1 for _ in seen)  # placeholder replaced by caller
    return {"mb": mb, "cap": cap, "slot_bytes": slot, "slots": slots,
            "hits": hits, "lookups": lookups, "misses": lookups - hits,
            "reexp_hits": reexp_hits,
            "overall_hit_rate": hits / lookups if lookups else 0.0}


def analyze(path: Path):
    data = path.read_bytes()
    rows = [REC.unpack_from(data, i) for i in range(0, len(data), REC.size)]
    assert len(data) % REC.size == 0
    seen_last = {}
    reexp = re_atk = re_def = 0
    hist = [0] * 40
    scored_hist = Counter()
    total_hist = Counter()
    max_scored = max_plain = 0
    for idx, (h, counter, scored, plain) in enumerate(rows, 1):
        scored_hist[scored] += 1
        total_hist[scored + plain] += 1
        max_scored = max(max_scored, scored)
        max_plain = max(max_plain, plain)
        prev = seen_last.get(h)
        if prev is not None:
            reexp += 1
            d = idx - prev
            hist[min(39, d.bit_length() - 1)] += 1
        seen_last[h] = idx
    # Re-expansion scan for hit-rate denominator, per cap/size.
    sims = []
    for cap in CAPS:
        for mb in SIZES_MB:
            slot = slot_bytes(cap)
            slots = prev_pow2((mb << 20) // slot)
            mask = slots - 1
            table = [None] * max(slots, 1)
            seen = set()
            hits = lookups = reexp_hits = re_exp_total = 0
            for h, counter, scored, plain in rows:
                if h == 0:
                    continue
                first = h not in seen
                if not first:
                    re_exp_total += 1
                idx = h & mask
                lookups += 1
                if table[idx] == h:
                    hits += 1
                    if not first:
                        reexp_hits += 1
                elif scored <= cap:
                    table[idx] = h
                seen.add(h)
            sims.append({
                "mb": mb, "cap": cap, "slot_bytes": slot, "slots": slots,
                "hits": hits, "lookups": lookups, "misses": lookups - hits,
                "reexp_hits": reexp_hits, "reexp_total": re_exp_total,
                "reexp_hit_rate": reexp_hits / re_exp_total if re_exp_total else 0.0,
                "overall_hit_rate": hits / lookups if lookups else 0.0,
            })
    return {
        "expansions": len(rows),
        "distinct_hash": len(seen_last),
        "reexpansions": reexp,
        "reexpansion_share": reexp / len(rows) if rows else 0.0,
        "histogram": hist,
        "scored_move_counts": dict(sorted(scored_hist.items())),
        "total_move_counts": dict(sorted(total_hist.items())),
        "max_scored_moves": max_scored,
        "max_plain_moves": max_plain,
        "median_scored_moves": sorted(x for x in
                                      [r[2] for r in rows])[len(rows) // 2]
        if rows else 0,
        "simulations": sims,
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dir", required=True)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    cells = {}
    for name in sorted(Path(args.dir).glob("*.bin")):
        cells[name.stem] = analyze(name)
    out = {"entry_layout": {"header_bytes": HEADER,
                            "move_bytes": MOVE_BYTES,
                            "caps": CAPS, "sizes_mb": SIZES_MB},
           "cells": cells}
    Path(args.out).write_text(json.dumps(out, indent=2) + "\n")
    print(json.dumps({cid: {k: v for k, v in c.items()
                            if k in ("expansions", "reexpansions",
                                     "reexpansion_share", "max_scored_moves",
                                     "median_scored_moves")}
                      for cid, c in cells.items()}, indent=2))
    for cid, c in cells.items():
        print(cid)
        for s in c["simulations"]:
            if s["slots"]:
                print(f"  {s['mb']}MB cap{s['cap']}: slots {s['slots']} "
                      f"rehit {s['reexp_hit_rate']:.3f} "
                      f"all {s['overall_hit_rate']:.3f}")


if __name__ == "__main__":
    main()
