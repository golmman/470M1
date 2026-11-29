# Plan 8 — F7: `foundation` closure

**Item:** F7 ([`initiative.md`](initiative.md)). **Session:** plan → execution.
**Status:** complete (2026-11-29). **Successor:** [`report8.md`](report8.md).

## Goal

Close `foundation`: run the code/architecture, documentation and workflow
audits required at initiative closure, record their findings, apply only the
audit-approved documentation fixes, write the closing report and update the
status line. No search, proof, checker-rule or default change; no ledger row.

## Scope

- **Code audit:** layer/crate dependencies, file sizes, `pub` surface,
  panic-like sites, `String` errors, duplicated logic, seam contract tests,
  `unsafe` justifications, dependency licences/ages/pins.
- **Documentation audit:** one home per fact, budgets, stale status, dead
  links, superseded decisions, `AGENTS.md` as entry point.
- **Workflow audit:** one-sitting fit, gate value, time cost, ignored/useless
  rules, at most one process change.
- **Fixes:** documentation and module-comment drift only. Code behaviour is
  out of scope; audit findings that need code become backlog items.

## Steps

1. Code census and `make test`/`make test-full` as read-only gates.
2. Documentation link/budget/status census and module-doc check.
3. Workflow read of plans/assets 1–7; record the one process change.
4. Apply approved fixes: dead links, budget trim, stale module comments,
   foundation history, ledger-row wording.
5. Write `docs/audits/audit2.md`–`audit4.md`, `report8.md`, close the status
   line in `plans/README.md` and `initiative.md`.
6. Re-run `make test` and `make test-full`; verify links and budgets.

## Gates (pre-registered)

1. **Correctness:** no code behaviour change; `make test-full` passes (fast
   and slow tests, `unsafe-feature`, veto 9/9 accepted, control rejected).
2. **Code audit:** layers/crates as in `architecture.md`; no non-test
   `String` error, bare panic, unjustified `unsafe` or over-wide `pub(super)`;
   file-size and pin exceptions recorded as findings with an owner action.
3. **Documentation:** every standing doc within budget, no dead relative
   link, status/history current, `AGENTS.md` still the entry point.
4. **Workflow:** all three audits written, findings have severities and owner
   actions, at most one process change proposed.
5. **Closure:** `report8.md` states the done definition item by item; the
   status is closed with carried findings named.

## Non-goals and risks

Out: splitting the four legacy files, re-pinning dependencies, any search or
proof change, a bench row. Under-scoping the audit would produce a false
closure; the findings are therefore carried into the next plan, not fixed
here.

**Session:** ~2 h.
