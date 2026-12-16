# Plan 8 measurements — B7 closure

Execution session, 2026-12-16, host `2dfe37a03b4b` ([`env.json`](env.json)):
aarch64, 8 CPUs, 16384 B pages, rustc 1.100.1 (20ddd0171 2026-11-25), cargo
1.100.1 (3acc79c0c 2026-11-05). Product tree at `be41c51`; only the owner's
`docs/notes/notes1.md` edit was uncommitted. This closure adds no timing
reading, factor, geomean, ledger row or scoreboard change.

## Closure checks

| Check | Result | Evidence |
| --- | --- | --- |
| `make test-full` | green: 241 fast Rust tests, 5 ignored Rust tests, 86 Python tests, `unsafe-feature` gate, veto (9 fixtures accepted, control rejected) | [`closure.json`](closure.json) |
| `make doc` | green | `cargo doc --workspace --no-deps` |
| Plan 7 evidence `.pvr` recheck | **90/90** accepted by `470MI check` and `provari check` | [`closure.json`](closure.json); proofs under [`../plan7/`](../plan7/README.md) |
| Plan 7 cold/prefill/warm invariants | cold 20/20 both configs; prefill 3,110,837 live, second compact byte-identical; held-out 5/5 both; root-hit 20/20 both, zero violations; base sha unchanged | [`../plan7/cold/results.json`](../plan7/cold/results.json), [`../plan7/prefill.json`](../plan7/prefill.json), [`../plan7/warm/results.json`](../plan7/warm/results.json) |
| Links and budgets | 0 dead links and 0 dead anchors; proofdb plans/reports/audits and touched docs within budget; over-budget standing docs named in audit 16 | audit 16 |
| Product change | none; `git diff` product paths empty; `Cargo.lock` unchanged | plan 8; report 8 |

The check binary used for the closure recheck was the current
`target/release/470MI` (`ca73cb69…7091c`, 74,210,320 B), and the oracle was
provari `v0.5.0` (`19816d03…504fec`, 72,384,528 B). Plan 7's evidence
binary was the plain bundled release `00b3cc9a…4e70e9`.

## Warm/cold evidence

No new reading was taken. The final warm/cold evidence is plan 7's B6
re-read, kept separate and reported in
[`../plan7/README.md`](../plan7/README.md) and
[`../plan7/cold/results.json`](../plan7/cold/results.json),
[`../plan7/prefill.json`](../plan7/prefill.json),
[`../plan7/warm/results.json`](../plan7/warm/results.json):

| Workload | Result |
| --- | --- |
| Cold (`goal-v1` strong 20, fresh DB per cell) | **20/20** defaults, **20/20** one thread; all 40 proofs accepted by both checkers; every DB verifies, `entries_added > 0`, zero hits/used/tail |
| Prefill (20 one-thread cold DBs) | union 3,862,878 records → 3,110,837 live entries (752,041 dead dropped), 77,269,128 → 62,216,788 B; second compact byte-identical; base sha256 `2dec2107…71a45ea` |
| Warm held-out 5 | **5/5** defaults, **5/5** one thread; all accepted by both checkers; 4/5 root hits each, the remaining cell adds entries |
| Warm root-hit 20 | **20/20** defaults, **20/20** one thread; `root_hits = 1`, `entries_added = 0`, `entries_used > 0`, copied DB byte-identical; all accepted by both checkers |
| Factor | none: cold and warm are apart, no mixed geomean, no warm-vs-cold or warm-vs-provari factor, no ledger row |

## Blind spots

One host, one binary and one cap from plan 7; this closure only rechecks
existing evidence and adds no timing claim. Process-kill/power-loss
durability remains B3's recorded blind spot, and the batching window has
injected-clock tests but no kill mid-sink-buffer test.
