# `tune` plan 3 evidence — the closure

2026-12-10, host `340fc781148c` ([`env.json`](env.json)): 8 CPUs,
cgroup 8 GiB, aarch64. This plan times nothing; the readings below are
same-tree checks and the test suite. No ledger row is booked.

## Build

| Build | Toolchain | sha256 | Matches plan 2 |
| --- | --- | --- | --- |
| plan 2 `ef` (booked) | rustc 1.100.0 | `225d68bc…c33631f` | — |
| `ef100` rebuild of HEAD | rustc 1.100.0 | `225d68bc…c33631f` | **yes** |
| `make release` on this host | rustc 1.100.1 | `f803b6aa…c2d8a2` | no (toolchain) |

Profile `pgo/aarch64.profdata` is `146acf88…` in both builds, with 0
mismatch warnings. The host's default toolchain moved from 1.100.0 to
1.100.1 since plan 2; under 1.100.0 the worktree rebuilds the booked
digest exactly, so HEAD is the program the rows were booked on. See
[`build.json`](build.json) and [`builds/ef100.json`](builds/ef100.json).

## Correctness

- `make test-full` green: 498 Rust and 82 Python tests, `unsafe-feature`,
  veto (fixtures accepted, controls rejected).
- `identity.py --expect bench/golden/tree-v2.json` 48/48 on `ef100` and
  48/48 on the host's `make release` binary; 0 mismatches, 0 censored
  ([`identity/`](identity/)).
- `identity.py --repeat bench/sets/guard.json:strong` on `ef100`, hand
  and default guides: 3/3 cells identical, proof bytes identical, logging
  and proofs do not move the counters ([`identity/`](identity/)).

## Files

| Path | What |
| --- | --- |
| `env.json` | the host probe (`PD19`) |
| `build.json`, `builds/ef100.json` | the three build digests and the cause of the mismatch |
| `identity/expect-v2-ef100.json` | `tree-v2` 48/48 on the booked digest |
| `identity/expect-v2-release.json` | `tree-v2` 48/48 on the 1.100.1 build |
| `identity/repeat-hand-ef100.json`, `identity/repeat-default-ef100.json` | guard-cell repeats, both guides |

## Blind spots

One host and one aarch64 toolchain pair. The 1.100.1 build is checked by
counters and proofs, not by timing; the plan's gate is the tree, not the
wall. The closure books no number, so no row's ruler is re-read here.
