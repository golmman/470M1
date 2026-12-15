# Plan 2 measurements — B2 store core

Execution session, 2026-12-15, host `06a1b06b0f59` ([`env.json`](env.json)):
aarch64, 8 CPUs, 16 KB pages, rustc 1.100.1, LLVM 23.1.5. Preflight tree was
clean at `11c62e7`; no `store` module and no dependency change existed before
the work. This plan books no timing row, ledger row or warm factor.

## Scope and code

Only `crates/atomic-470m1/src/store/**` and `lib.rs` (`pub mod store`) changed
in product code; no search, rules, proof, checker, CLI, existing test,
`Cargo.toml` or `Cargo.lock` change. Non-test store files:

| File | Bytes | Responsibility |
| --- | ---: | --- |
| `mod.rs` | 8,787 | `Fact`, `Store` (`open`/`get`/`add`/`commit`), `Stats`, `CompactReport`, `Health` |
| `error.rs` | 10,004 | one typed `Error` with path, offset, cause, remedy; `IoOp` |
| `frame.rs` | 7,987 | 12-byte header, frame codec, recovery load, commit append |
| `compact.rs` | 5,876 | sorted canonical rewrite, temp naming/cleanup, directory sync |
| `record.rs` | 4,679 | fixed 20-byte record codec and field rules |
| `crc.rs` | 1,167 | CRC-32C (Castagnoli), check value `0xE3069283` |

Files under ~10 KB of non-test code; no `unwrap`/`expect`/`panic!` outside
tests. The live map and file format match `measurements/plan1/design.md` §1–2;
no format drift was found.

## Tests and gates

| Command / gate | Result |
| --- | --- |
| Make baseline before work | `make test` green (95 prover lib tests) |
| `make test` after work | green: fmt, clippy `-D warnings`, licence, workspace tests (122 prover lib tests, +27 store), 83 Python tests |
| `make doc` | green |
| `make test-full` | green: ignored bench cells 19.24 s, differential 1.83 s, unsafe-feature gate and veto (all fixtures accepted, all controls rejected) |
| Bytes | header/record/frame goldens pinned; CRC-32C check vector; round-trip of key 0/`u64::MAX`, move 0 and all 28,224 valid `proof_bits`, length 0/1023, limit 0/99/`ANY`; every invalid field returns its typed error at its offset |
| Semantics and recovery | dominance, shortest-per-counter, trade-offs, `ANY`, idempotent duplicates, dead/live counts after reload; all truncated cuts of a second frame ignored/counted; bad frame/record errors carry exact offsets; tail repaired by next commit |
| Compaction | live lookups preserved; dead dropped; insertion-order independent sorted bytes; empty gives 12-byte header only; chunking at 2 records gives 3 frames for 5 records; stale temps ignored/removed; failed rewrite leaves target whole and cleans its temp |
| No regression | no product path calls `store`; existing golden/proof tests included in green full suite |

Evidence for the pinned goldens lives in the store contract tests:
`header_and_wire_bytes_are_pinned` pins the 12-byte header
`3437304d3150444201000000`, the 20-byte record
`0807060504030201ca36ff03ff01000042ab1db6`, and the one-record frame
`010000001400000007000000000000000000040063010000ae31999e05b232c6`; the CRC
test pins `"123456789" -> 0xE3069283`. All store tests are fast unit tests in
`cargo test`; no slow or ignored test was added.
