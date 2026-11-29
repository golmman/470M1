# Audit 1 — the `pub(super)` surface of plans 5–6

**Date:** 2026-11-29. **Type:** code / architecture, focused on visibility.
**Scope:** every `pub(super)` declaration in `src/dfpn/`, `src/moves/` and
`src/format/`, i.e. the surface added by `foundation` plans 5 and 6.
**Session:** audit; implements nothing.

## Method

Read-only census with `rg`, then for each declaration: does another module in
the same tree call the function/method or read/construct the field/constant?
Call sites in the defining file, comments, imports and test modules do not
count. `cargo test` was run as a read-only check.

## Census

| Tree | Plan | Declarations | Sibling-driven | Wider than needed |
| --- | --- | ---: | ---: | ---: |
| `dfpn/` | 5 | 89 | 78 | **11** |
| `moves/` | 6 | 7 | 7 | 0 |
| `format/` | 6 | 14 | 14 | 0 |

`format/source.rs:31` carries two declarations on one line (`Closure` and its
tuple field), hence 14 declarations in 13 lines. The `pub(super)` text in the
`mod.rs` headers is prose, not a declaration.

## Findings

### F1 — Low: seven plan-5 helpers are visible to all of `dfpn` but used only in their own module

| Item | Declared | Only caller |
| --- | --- | --- |
| `expand::last_children` | `expand.rs:92` | `children`, same file |
| `simulate::simulate_defences` | `simulate.rs:105` | `simulate`, same file |
| `simulate::on_line` | `simulate.rs:198` | `simulate`/`simulate_defences`, same file |
| `memory::seen` | `memory.rs:49` | `read_filter`, same file |
| `memory::prefetch_seen` | `memory.rs:79` | `prefetch_child`, same file |
| `tick::progress` | `tick.rs:36` | `tick`, same file |
| `record::drop_mates` | `record.rs:169` | `keep_attacker`/`add_proof`, same file |

Dropping `pub(super)` from these seven is a pure visibility change: no caller
outside the defining module exists, and no test calls them. This contradicts
the rule stated in `dfpn/mod.rs`: “a method one module calls from another is
`pub(super)`”.

### F2 — Low: four plan-5 constants are similarly over-wide

| Item | Declared | Use |
| --- | --- | --- |
| `memory::PROOF_MB_A_SECOND` | `memory.rs:197` | `proofs_needed`, same file |
| `memory::PROOF_BYTES_A_NODE` | `memory.rs:198` | `proofs_needed`, same file |
| `memory::MOST_ONE` | `memory.rs:202` | `split`, same file |
| `tick::PROGRESS_TABLE_CLUSTERS` | `tick.rs:15` | `progress`, same file |

All four can be private. `PROGRESS_EVERY` (`tick.rs:12`) is correctly
`pub(super)` because `mod.rs` imports it.

### F3 — Pass: the plan-6 surface is sibling-driven

Every `pub(super)` in `moves/` (7) and `format/` (14) has a real caller or
field access in another module of its tree. The `Closure` tuple field is
visible because `walk`/`encode` construct `Closure(source)`; that could be
narrowed with a constructor, but it is not an unused item and the current form
keeps the existing call sites unchanged.

### F4 — Pass: no leak outside the trees

No `pub(crate)` was added by plans 5–6: the only ones in scope are the
pre-existing `Mover::check_squares` and the test-only `format::tests`. No
`pub(super)` item is re-exported as `pub`; the public `dfpn`, `moves` and
`format` paths named in the plans are unchanged. `pub(super)` therefore stops
exactly at its tree, as `dfpn/mod.rs` and `moves/mod.rs` claim.

### F5 — Info: the reports overstate the invariant

Reports 5 and 6 say “a helper one module calls from another is `pub(super)`”.
The 11 items above are visible despite not being called from another module.
This is documentation drift, not an API leak; the code rule should read
“private unless a sibling calls it”.

## Verdict

The surface is bounded correctly: nothing escapes `dfpn`, `moves` or `format`,
and plan 6 is clean. The only defect is 11 unnecessary `pub(super)`
declarations, all from plan 5. They have no runtime effect and no correctness
risk; they widen the maintenance surface and make the stated rule false.

**Owner action:** fix in the next `dfpn`-touching plan (or F7's code audit) by
removing the 11 `pub(super)` markers and correcting the `mod.rs`/report
wording. No new backlog item or decision is needed.
