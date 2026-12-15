#!/usr/bin/env python3
"""Plan 1 proof-walk overlap census (one-off).

No repository tool walks proofs for positions (the plan's probe): the walker
is a scratch build from `/tmp/plan1-census` (patch in `census.patch`) whose
`format::walk` emits one line per visited position: `a` attacker to move,
`d` defender to move, `w` attacker position whose move is written in the
.pvr. The key is the position's full 64-bit key (`Position::hash`, board,
side, castling and legal en passant; no clocks).

Usage:
  census.py walk --walker BIN --raw DIR
  census.py analyze --raw DIR --out overlap.json
"""
import argparse, hashlib, json, subprocess
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROOFS = HERE / "proofs"
RESULTS = PROOFS / "results.json"


def walk(args):
    raw = Path(args.raw)
    raw.mkdir(parents=True, exist_ok=True)
    cells = json.loads(RESULTS.read_text())
    ids = [c["id"] for c in cells if c.get("proof")]
    for cid in ids:
        proof = HERE / cells[[c["id"] for c in cells].index(cid)]["proof"]
        out = raw / f"{cid}.tsv"
        run = subprocess.run([args.walker, str(proof)], capture_output=True, text=True, check=True)
        out.write_text(run.stdout)
        print(cid, len(run.stdout.splitlines()), run.stderr.strip(), flush=True)


def stats(events, proofs_for_key):
    """Totals for one subset: events is list of (proof_id, key)."""
    total = len(events)
    by_proof = defaultdict(set)
    occurrences = defaultdict(int)
    proof_count = defaultdict(set)
    for cid, key in events:
        by_proof[cid].add(key)
        occurrences[key] += 1
        proof_count[key].add(cid)
    distinct = len(occurrences)
    shared_keys = {k for k, ps in proof_count.items() if len(ps) >= 2}
    shared_occ = sum(occurrences[k] for k in shared_keys)
    within_repeats = total - sum(len(keys) for keys in by_proof.values())
    return {
        "occurrences": total,
        "distinct": distinct,
        "within_proof_repeats": within_repeats,
        "keys_in_multiple_proofs": len(shared_keys),
        "shared_occurrences": shared_occ,
        "shared_share": round(shared_occ / total, 6) if total else None,
        "occurrences_per_distinct": round(total / distinct, 4) if distinct else None,
    }


def analyze(args):
    raw = Path(args.raw)
    cells = json.loads(RESULTS.read_text())
    per_cell = []
    all_events, attack_events, written_events = [], [], []
    headers = {}
    for cell in cells:
        if not cell.get("proof"):
            continue
        cid = cell["id"]
        proof = HERE / cell["proof"]
        header = json.loads(proof.read_bytes().split(b"\n", 1)[0])
        headers[cid] = header
        events = []
        for line in (raw / f"{cid}.tsv").read_text().splitlines():
            kind, key = line.split("\t")
            events.append((kind, key))
        a = [(cid, k) for kind, k in events if kind == "a"]
        d = [(cid, k) for kind, k in events if kind == "d"]
        w = [(cid, k) for kind, k in events if kind == "w"]
        keys = {k for _, k in a + d}
        assert keys, f"{cid}: no positions visited"
        assert len(w) == header["positions"], (
            f"{cid}: written attacker positions {len(w)} != header positions {header['positions']}")
        all_keys = [k for _, k in a + d]
        per_cell.append({
            "id": cid,
            "header_moves": header["moves"],
            "header_positions": header["positions"],
            "proof_bytes": cell["proof_bytes"],
            "occurrences": len(a) + len(d),
            "distinct": len(set(all_keys)),
            "within_proof_repeats": len(a) + len(d) - len(set(all_keys)),
            "attacker_occurrences": len(a),
            "attacker_distinct": len({k for _, k in a}),
            "defender_occurrences": len(d),
            "defender_distinct": len({k for _, k in d}),
            "written_occurrences": len(w),
            "written_distinct": len({k for _, k in w}),
            "written_matches_header": len(w) == header["positions"],
        })
        all_events += [(cid, k) for kind, k in events if kind in ("a", "d")]
        attack_events += a
        written_events += w

    all_stats = stats(all_events, None)
    attacker_stats = stats(attack_events, None)
    written_stats = stats(written_events, None)
    # Cross-proof set counts, all positions and attacker-only.
    def cross(events):
        pc = defaultdict(set)
        for cid, k in events:
            pc[k].add(cid)
        regions = {"one_proof": 0, "two_plus_proofs": 0}
        occ = defaultdict(int)
        for cid, k in events:
            occ[k] += 1
        occ_regions = {"one_proof": 0, "two_plus_proofs": 0}
        for k, ps in pc.items():
            region = "two_plus_proofs" if len(ps) >= 2 else "one_proof"
            regions[region] += 1
            occ_regions[region] += occ[k]
        return {"distinct_keys": regions, "occurrences": occ_regions}

    out = {
        "walker": "scratch /tmp/plan1-census, format::walk hook (census.patch)",
        "key": "Position::hash: board, side to move, castling, legal en passant; no clocks",
        "proofs": len(per_cell),
        "unproved_excluded": [c["id"] for c in cells if not c.get("proof")],
        "primary": {
            "definition": "occurrences of keys visited in >=2 distinct proofs / all visited position occurrences",
            **all_stats,
            "cross_proof_sets": cross(all_events),
        },
        "attacker_only": {
            "definition": "attacker-to-move visited positions (the ProofSource/export side)",
            **attacker_stats,
            "cross_proof_sets": cross(attack_events),
        },
        "written_attacker": {
            "definition": "attacker positions whose move is written in the .pvr (header positions)",
            **written_stats,
            "cross_proof_sets": cross(written_events),
        },
        "checks": {
            "every_proof_has_at_least_one_position": True,
            "written_attacker_occurrences_equal_header_positions": all(
                c["written_matches_header"] for c in per_cell),
            "written_attacker_total": len(written_events),
            "header_positions_total": sum(c["header_positions"] for c in per_cell),
        },
        "per_cell": per_cell,
    }
    Path(args.out).write_text(json.dumps(out, indent=2) + "\n")
    print(json.dumps({k: out[k] for k in ("proofs", "primary", "attacker_only", "written_attacker", "checks")}, indent=2))


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    sub = p.add_subparsers(dest="cmd", required=True)
    w = sub.add_parser("walk")
    w.add_argument("--walker", required=True)
    w.add_argument("--raw", required=True)
    w.set_defaults(func=walk)
    a = sub.add_parser("analyze")
    a.add_argument("--raw", required=True)
    a.add_argument("--out", required=True)
    a.set_defaults(func=analyze)
    args = p.parse_args()
    args.func(args)
