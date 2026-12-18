# Plan 3 measurements — resumable long runs, checkpoints and warm segments

Execution session, 2026-12-17, host `311e67a64c50`: aarch64, 8 CPUs, 16 KiB
pages, 8 GiB cgroup memory cap; rustc/cargo 1.100.1. Release binary
`4111d681…03df6e` (`make release`, bundled data, existing PGO profile; profile
warnings only on the changed guide-error/checkpoint functions; no profile
retrain because this plan books no speed row); pre-plan-3 baseline binary
`bec60ba9…e76241`. Data `3d76258c…` / `51be8f47…`. One process at a time; no
ledger row, score or milestone claim.

[`driver.py`](driver.py) is the one-off driver (PD22: no existing tool covers
checkpoint cost/recovery or chained warm segments). It writes only parsed JSON
here and deletes every scratch checkpoint, database, proof and temporary file
from `/workspace/plan3-scratch`; no raw transcripts or large files are
committed. [`env.json`](env.json) records host, toolchain, digests and gates;
[`checks.json`](checks.json) aggregates every case and gate.

## Snapshot cost and interval choice

Bounded `nf3-d6` probes, default learned guide, `--threads 1`, `--seconds 1`,
`--checkpoint-seconds 0.001` so the 1 s wall cap stops right after one
generation (write count 1). Splits are `needed = 2 MB` (`--seconds 1`):
1024 MB gives table 512 / proofs 511 / memo 1 MB; 4096 MB gives 2048 / 2047 /
1 MB. Snapshot bytes cover the versioned header, metadata, search and guide
state, full table and proof-table slots, raw filter state and footer; the
write wall is the stop-to-resume pause: temporary file creation, streaming
encode with CRC-32C, file sync, previous-generation hard link, rename and
directory sync.

| Memory | Split (T/P/M MB) | Snapshot bytes | Write wall, 2 runs | Stall at 300 s |
| ---: | --- | ---: | --- | ---: |
| 1024 MB | 512/511/1 | 1,078,417,198 | 3,090 / 3,053 ms | 1.03% |
| 4096 MB | 2048/2047/1 | 4,299,642,670 | 12,320 / 12,252 ms | 4.11% |

Evidence: [`cost.json`](cost.json). **Default interval: 300 s** — the rule is
stall at most 5% of the interval and at least 60 s; 12.320 / 300 = 4.11% at
4096 MB, with margin for a slower disk. `--checkpoint-seconds` overrides it.

The first implementation wrote fields through an unbuffered generic writer
(one syscall per 8-byte word) and took 121 s for the 1024 MB snapshot; adding
1 MiB buffered I/O around the file codec cut it to 3.09 s and 12.32 s. The
default path never enters this code.

## Identity, recovery and typed errors

[`identity.json`](identity.json), `core`, hand guide, 8 MB, 30 s:

- Uninterrupted checkpointed (10 generations) matches the unchecked run on
  all counters, root and `.pvr` bytes (mate 14, 399,732 nodes, 4,393,213 child
  evals).
- SIGTERM after the first generation interrupted at 18,432 nodes; resuming
  from that file reached the same counters and `.pvr` bytes.
- Truncating the 10th generation to half recovered generation 9 (4,269,066
  bytes tail reported) and still reached the same counters; resuming from the
  prior generation or crash debris leaves no false win and no proof written.
- Wrong seed, guide, memory, eval limit, root, version, magic and section
  checksum each exit 2 with the field named and a remedy.
- [`crash-write.json`](crash-write.json): SIGKILL during the next
  checkpoint's temporary write left the earlier generation byte-identical;
  resume opened it successfully.
- Integration tests in [`tests/checkpoint.rs`](../../../../../tests/checkpoint.rs)
  cover flags/TOML/JSON/errors, exact stop+resume, model memo state and digest
  mismatch, torn tails, DB prefix enforcement with extra facts ignored, and
  crash debris.

## Warm segments at 4096 MB on real disk

[`segments.json`](segments.json), `nf3-d6`, defaults (model guide, 8 threads),
4096 MB, 10 s stop cap, scratch database on `/workspace` (real NVMe, not
tmpfs), deleted after verify:

| Segment | Stop | Nodes | Facts added | Loaded prior entries | DB entries / bytes | Verify |
| ---: | --- | ---: | ---: | ---: | --- | --- |
| 1 | deadline | 20,745,711 | 1,858,779 | 0 | 1,858,767 / 37,181,052 | ok, tail 0 |
| 2 | deadline | 11,843,365 | 214,742 | 1,858,767 | 2,073,509 / 41,477,080 | ok, tail 0 |

Both segments exit 0 with no win and no proof; segment 1 stopped at root
420,702/139,901, table 8.8%, proofs 1.0%; segment 2 loaded and reused the
first segment's committed facts and stopped at root 273,904/70,643, table
4.3%, proofs 0.1%. This is a bounded chained-segment probe; it
did not reach `proofs_full` (report 1 extrapolates ~41–47 min at 4096 MB per
segment). The capacity recipe is the documented one: 4096 MB, a real-disk
database, and fresh processes over the database when a segment stops.

## Regression and gates

- [`regression.json`](regression.json): baseline `bec60ba9…` and candidate
  `4111d681…` match counters and `.pvr` bytes on the three guard cells and the
  default model `core` cell.
- [`identity-tree-v2.json`](identity-tree-v2.json): 48/48 golden searches
  match at `--threads 1`, CPU 4; zero mismatches, zero censored.
- `make test`, `make test-full` (including slow, `unsafe-feature`, veto 9
  accepted / 1 control rejected), `make doc` and the licence gate pass; no new
  dependency, unsafe site, scoreboard or ledger change.
