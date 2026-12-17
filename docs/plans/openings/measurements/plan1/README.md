# Plan 1 measurements — opening scale probe

Execution session, 2026-12-17, host `311e67a64c50` ([`env.json`](env.json)):
aarch64, 8 CPUs (all pinned `0-7`), 16384 B pages, rustc 1.100.1, cargo
1.100.1; `target/release/470MI` `065cf6d2…f9fb042` (bundled, `pgo/aarch64`
profile `72a4722e…`), provari `v0.5.0` `19816d03…`; network `3d76258c…`,
model `51be8f47…`. Clean tree at `e4f48a6` (plan 1 docs only); `make test`,
`make veto` and the licence gate green. One process at a time; defaults
(model guide, all cores = 8, seed 0); no ledger row, factor or score claim.

One-off [`probe.py`](probe.py) (PD22: it streams the 1-second progress lines
into a parsed series and records final JSON, wall, exit code, database
stats/verify and checker verdicts; no reusable tool captured that series
plus database state). It books nothing and removes each `/tmp` database
after stats/verify. Progress counts are rounded by the log formatter; exact
totals are `final_json`. No win was found; no `.pvr` was produced.

## Probe A — 192 MB, 300 s cap (both positions, fresh DB)

Effective split (`--seconds 300`): `proofs_needed` 450 MB, table 48 MB,
proof share 144 MB, memo 0 MB. Both runs hit `proofs_full` before the cap
(the final JSON carries `error: the proofs filled their memory`; the stop
lands between 1-second log ticks, so no progress line shows `proofs full`).

| Position | Stop | First 90% fill | Final root | Nodes | Child evals | Facts added | DB bytes | Nodes/s | Evals/s | Facts/s | Fill at stop |
| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `nf3-d6` | 228.9 s | 134.5 s | 921,747 / 337,595 | 259,323,818 | 3,983,702,025 | 14,195,653 | 283,958,264 | 1,133,086 | 17.41M | 62.0k | proofs 90% |
| `start` | 290.2 s | 137.7 s | 1,134,597 / 223,498 | 270,002,657 | 4,180,115,652 | 15,753,543 | 315,122,808 | 930,280 | 14.40M | 54.3k | proofs 90% |

Evidence: [`A-nf3-d6.json`](A-nf3-d6.json), [`A-start.json`](A-start.json).
Wall times were 230.3 s and 291.9 s; both databases verified
(`verify.ok = true`, zero ignored tail bytes).

## Probe B — 4096 MB, 600 s cap (both positions, fresh DB)

4096 MB is below half of host RAM (15.3 GiB total, 8 GiB cgroup cap) and was
recorded in `env.json`. Effective split (`--seconds 600`): needed 900 MB,
table 2048 MB, proof share 2047 MB, memo 1 MB. Neither run hit
`proofs_full`; the table filled 100% and then only slowed the search.

| Position | Stop | Table 100% | Final root | Nodes | Child evals | Facts added | DB bytes | Nodes/s | Evals/s | Facts/s | Proofs fill |
| --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `nf3-d6` | 600.0 s cap | 290.3 s | 1,853,463 / 654,486 | 610,371,298 | 9,467,291,829 | 51,903,792 | 1,038,227,976 | 1,017,272 | 15.78M | 86.5k | 19% |
| `start` | 600.0 s cap | 316.6 s | 2,500,252 / 456,057 | 593,994,912 | 9,389,206,040 | 58,534,773 | 1,170,867,012 | 989,977 | 15.65M | 97.6k | 22% |

Bytes per fact are 20.00 on every database run. Root proof/disproof numbers
grew 18.8x / 22.6x on `nf3-d6` and 23.5x / 18.3x on `start` from the 1 s
sample to 600 s, with no convergence or refutation. Evidence:
[`B-nf3-d6.json`](B-nf3-d6.json), [`B-start.json`](B-start.json).

## Probe C — 1024 MB, 150 s and 300 s (`nf3-d6`)

Effective split is the same at both caps: table 512 MB, proof share 511 MB,
memo 1 MB (needed 225/450 MB). Two 150 s runs shared one fresh database; the
second was warm from the first. The continuous run used a fresh database.

| Run | Nodes | Child evals | Facts added | Reused / hits | Root at 150 s | Final root | Proofs fill | DB entries | DB bytes |
| --- | ---: | ---: | ---: | --- | --- | --- | ---: | ---: | ---: |
| continuous 300 s | 328,314,213 | 5,115,294,216 | 24,605,104 | — | 959,979 / 295,139 | 1,242,841 / 428,390 | 37% | 24,605,027 | 492,174,380 |
| seg 1 cold 150 s | 157,368,380 | 2,418,822,047 | 12,636,872 | — | 946,590 / 301,453 | 946,590 / 301,453 | 19% | 12,636,830 | 252,774,508 |
| seg 2 warm 150 s | 63,619,347 | 1,000,600,778 | 1,218,107 | 5,328,437 used / 23,506,312 inner hits | 635,621 / 215,670 | 635,621 / 215,670 | 2% | 13,854,935 | 277,154,168 |

Segments total 220,987,727 nodes (67.3% of continuous), 3,419,422,825 child
evals (66.8%), 13,854,979 facts added (56.3%) and 277,154,168 DB bytes
(56.3%). Seg 2 loaded 12,636,830 entries, used 5,328,437 (42.2%), made
939,505,105 lookups for 23,506,312 hits, had `root_hits = 0`, and added
1,218,107 new facts. Warm segments reduce work at equal wall but restart the
search from the root with warm facts: they change the trajectory (nodes,
evals, facts and root numbers differ from continuous) and lower the node
rate (seg 2 424k/s vs continuous 1.09M/s). Evidence:
[`C-continuous.json`](C-continuous.json), [`C-seg1.json`](C-seg1.json),
[`C-seg2.json`](C-seg2.json).

## Integrity and cleanup

[`checks.json`](checks.json): all seven runs exit 0 with their recorded
config (threads 8, model guide, seed 0, recorded seconds/memory); series
parse, elapsed and node samples are monotone, fills are in `[0, 1]`; final
JSON counters meet the last sample's lower bound (the rounded `B-start`
progress line reads 594.0M against exact 593,994,912, above its 593.95M
lower bound); every database verified and was deleted after stats/verify
(`C-seg1` kept its database for `C-seg2` by design); no `/tmp` database
remains. No raw transcripts or large database files are committed.
