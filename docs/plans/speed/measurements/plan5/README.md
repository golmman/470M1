# Plan 5 measurements — V3, the `atomic-movegen` ask

Execution session, 2026-12-13, host `0aa5dec9aa8f` ([`env.json`](env.json)):
aarch64, 8 CPUs (0–3 Icestorm, 4–7 Firestorm), 16 KB pages, rustc 1.100.1.
Cap 10 s, 192 MB, seed 0, one process at a time; single-thread runs pin CPU 4.
Commands are in [`readings.sh`](readings.sh); gates in
[`gates.py`](gates.py) / [`gates.json`](gates.json). No product source, pin,
profile or ledger row.

**Outcome:** `V3` closes with one ask, `W11`, in
[`../../../movegen/wishlist4.md`](../../../movegen/wishlist4.md). The release binary
is `01343361…fd2c32` (profile `52cd23a5…`, 0 warnings); identity is 48/48 for
the release and the probe binary; the three probe proofs are byte-equal and
accepted by both checkers.

## Probe build and the gate 3 miss

The plan asked for a debug-info copy of the release tree with the committed
profile. It builds, has identical counters, zero mismatch warnings and the
committed profile digest, but times **1.1052** of the release binary (bar
0.004): on this toolchain the profile-guided codegen is not effective with
debug info. The plan's fallback is followed: the sampled profile is
**symbol-only** on the release binary ([`profile/record-symbol.json`](profile/record-symbol.json))
and the blind spot is recorded. The callgrind census uses the debug copy,
where instruction and call counts are exact.

The symbol-only re-read sees only **0.67%** of self time in
`atomic_movegen::*` (aggregate over `dfc0`, `1051`, `db6a`; per cell 0.59 /
0.64 / 1.03). The hot crate functions are inlined into our frames, so
`child_effect_with_occupancy` and `castling_rights_after` do not appear by
symbol. The census supplies them.

## Census (gate 4)

[`census/census.json`](census/census.json) is two callgrind passes on the
ten-FEN hot-path probe (`--evals 200000`, CPU 4). The two passes are identical
(0.0% difference; bar 1%).

| Fact | Ir/call | calls/node | dfc0 share |
| --- | ---: | ---: | ---: |
| `castling_rights_after` | **18.32** | **13.26** | **1.16%** |
| `child_effect_with_occupancy` | **35.48** | **81.20** | **11.10%** |

The `dfc0` shares come from one extra callgrind pass on the adopted debug
probe: 397,250,636 Ir over 11,623 nodes (27,359 Ir/node). Instructions are a
diagnostic, not a wall claim.

## Prototype target (ask rule, gate 5)

[`census/fast.patch`](census/fast.patch) is a local copy of
`atomic-movegen` 2.11.0 with only the proposed fast path: an early return when
the rights are zero, a table indexed by the origin square, and the existing
capture/post-blast path. It passes the crate's 196 unit tests. The comparison
is on no-PGO debug builds of HEAD, same ten FENs and census:

| Side | castling | child effect Ir/call | two functions Ir |
| --- | --- | ---: | ---: |
| current | 18.32 | 33.15 | 235.67M |
| fast | inlined, no call | **30.61** | **203.06M** (**-13.84%**) |

Nodes are identical (80,304). The call count per node moved 81.20 -> 82.60
when the helper was inlined; the per-call figures are diagnostics.
[`census/prototype.json`](census/prototype.json) holds the comparison.

Prototype build (all under `/tmp`, nothing committed): copy the registry crate
to `/tmp/plan5-fast`, apply `census/fast.patch`, copy HEAD to
`/tmp/plan5-currentprover` and `/tmp/plan5-fastprover`, add
`[patch.crates-io] atomic-movegen = { path = "/tmp/plan5-fast" }` to the fast
copy, build both with `RUSTFLAGS="-Cdebuginfo=2"` and
`CARGO_PROFILE_RELEASE_DEBUG=2`, then run `census.py` on each binary. The
crate's own `cargo test --lib --release` passes 196 tests on the patched copy.

## Other files

| File | What |
| --- | --- |
| [`builds/release.json`](builds/release.json) | release digest, profile and warnings |
| [`builds/probe.json`](builds/probe.json) | debug-info build, wall gate miss, counters |
| [`builds/probe-ab.json`](builds/probe-ab.json) | release vs probe, 5 repeats |
| [`identity/`](identity/) | `tree-v2` 48/48 for both binaries |
| [`proofs.json`](proofs.json) | three probe cells, bytes and both checkers |
| [`profile/record-symbol.json`](profile/record-symbol.json) | symbol-only sampled profile; [`profile/symbols.json`](profile/symbols.json) is the `atomic_movegen::*` aggregate |
| [`census/census.py`](census/census.py) | one-off ten-FEN callgrind census |
| [`proofs.py`](proofs.py) | one-off proof equality and checker gate |

Blind spots: one host and CPU family; no PMU; the sampled profile cannot see
inlined crate frames; the prototype is not a product build and has no
whole-binary wall A/B. The ask is a request, not a plan.
