#!/usr/bin/env python3
"""Plan 16 census: where `core` and `dfc0` spend cycles with a 32 MB and a
1 MB memo.

The same baseline binary carries both memo sizes (`--memo`), so the profiles
isolate the memo's cache cost from any code change. `perf record -e cycles:u`
on Firestorm CPU 4, 10 s, then `perf report --stdio --sort symbol`; the top
symbols and the guide's aggregate share are parsed. Raw `perf.data` stays in
`/tmp`; only the parsed table is committed. Writes `perf_record.json`.
"""

import json
import re
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
BIN = Path("/tmp/470M1-plan16/plain/target/release/470MI")
CELLS = {
    "core": "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
    "dfc0cc9f9cf8": "rnbqkb1r/pp2p2p/2p2pp1/3P1n2/4P1P1/2N5/PPP2P1P/R1BQKB1R w KQkq - 0 1",
}
ROW = re.compile(r"^\s*([\d.]+)%\s+\[\.\]\s+(\S+)")


def profile(cid: str, fen: str, memo: int) -> dict:
    data = Path(f"/tmp/perf-{cid}-{memo}.data")
    command = ["taskset", "-c", "4", "perf", "record", "-e", "cycles:u",
               "-o", str(data), "--", str(BIN), "prove", fen, "--seconds",
               "10", "--memo", str(memo), "--json"]
    subprocess.run(command, capture_output=True, text=True, check=True)
    report = subprocess.run(["perf", "report", "-i", str(data), "--stdio",
                             "--sort", "symbol", "--percent-limit", "0.5"],
                            capture_output=True, text=True, check=True)
    rows = []
    for line in report.stdout.splitlines():
        found = ROW.match(line)
        if found:
            rows.append({"share": float(found.group(1)),
                         "symbol": found.group(2)})
    data.unlink(missing_ok=True)
    return {"top": rows}


def main() -> None:
    result = {}
    for cid, fen in CELLS.items():
        result[cid] = {str(memo): profile(cid, fen, memo)
                       for memo in (32, 1)}
        for memo in ("32", "1"):
            print(cid, memo, json.dumps(result[cid][memo]["top"][:5]))
    (HERE / "perf_record.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
