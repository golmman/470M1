# Decisions — product level

Decisions that bind the whole product, not one initiative. A decision changes
only through a new dated entry; an initiative's `decisions.md` holds what
binds only that initiative.

| # | Level | Decision | Resolution |
| --- | --- | --- | --- |
| PD1 | Goal | Reference and goal metric | latest provari release, all features, equal threads; `strong` + `held-out` sets; hand column kept as guard |
| PD2 | Goal | Determinism | counters reproducible at `--threads 1`; threaded runs are claimed by checkers and repeat statistics |
| PD3 | Detail | Output channels | result on stdout, human-readable logs and errors on stderr |
| PD4 | Direction | Sequencing | `foundation` first, then `guided` -> `parallel` -> `proof-db` -> openings |
| PD5 | Goal | Scope | learned guide, tablebases, threads and a proof database are in scope; web, UCI and draw/loss proofs are not |
| PD6 | Goal | Claims and formats | both checkers, `.pvr` v1 is the claim format; the proof database is internal |
| PD7 | Direction | Audits | code/architecture, documentation and workflow audits replace kill reviews |
| PD8 | Direction | Roles and git authority | AI builds, tests and reviews; the owner guides, senses and commits |
| PD9 | Detail | Configuration and CLI | `clap` + `serde` + `toml`; one typed config per command |
| PD10 | Detail | Error model | typed errors per layer; exit codes mapped only in the binary |
| PD11 | Detail | Documentation structure | standing docs in `docs/`; initiatives hold only initiative state |
| PD12 | Goal | Reference pin and proof format | hold provari `v0.5.0` and `.pvr` v1; re-pin plan on or after 2026-12-07 |
| PD13 | Goal | Threads for `beat-provari` | `N = 1` on both sides; `parallel` serves the opening milestones |
| PD14 | Detail | `foundation` carry-overs | refactor wall gate a diagnostic; elapsed time; split when touched; pin `serde_json`; `goal-v1` books |
| PD15 | Detail | Crate naming | `atomic-470m1` / `-check` / `-app`: letter prefix + repository string verbatim; `atomi` never a prefix |
| PD16 | Goal | Best against best | best provari vs best `470MI`, one host and session, shared limits; a single-thread and a multi-thread score; defaults only |
| PD17 | Goal | Reference frozen | provari `v0.5.0` and `.pvr` v1, no re-pin date; an upgrade is an owner-triggered plan |
| PD18 | Direction | Owner interface | decision levels; five-line owner summary; dashboard with one headline; goal readback; intent-only kickoff prompts |
| PD19 | Goal | No fixed bench host | each session probes its machine; scores hold per host; a host change re-baselines without asking; no build-time CPU assumption |
| PD20 | Detail | Memo default | the learned guide's automatic memo is 1 MB when the proof share has a surplus, else 0; `--memo` overrides |
| PD21 | Goal | Table size and the hand guard | a table-size change is a tree change: its hand guard is wall plus claims, not tree identity; the 144 MB auto split was tried and not adopted (plan17: 1.0049 strong, 1.0654 guard; plan17a: 0.9776 internal `ms` / 1.0105; plan18: 0.9901 wall / 1.0178 guard, over its 0.99 gate) |
| PD22 | Direction | Measurement tools | check and extend the tested tools in `bench/` and `scripts/` before writing a measuring script; a second copy becomes a tool |
| PD23 | Direction | Park `guided`, `parallel` next | `guided` parked at 1.0477, not closed; plan 23 dropped; one re-entry plan (length-capped first pass, bar `<= 0.95`); amends `PD4` |
| PD24 | Goal | All cores by default | `prove` defaults to the machine's available cores; `--threads 1` stays exact and names every one-thread instrument and row; the `18985` detour is the search's, outside `parallel` |
| PD25 | Goal | The goal ruler stays `m1t` | question 2's default: the multi-thread score keeps provari's one-thread best as its reference; the equal-threads lines are shown beside it, never as the score |
| PD26 | Goal, Direction | Close `guided`, open `solo` | the goal stays (question 3); `guided` closed, its milestone gates moved to `solo`, which measures where the one-thread run loses before any lever and parks if its levers cannot reach 1.0; supersedes `PD23`'s re-entry, amends `PD4` |
| PD27 | Goal, Direction | `tune` before `proof-db` | question 15: `proof-db` stays next, after one probe of the search's inherited constants (`tune`); a GO adds one adoption plan; amends `PD4` |
| PD28 | Direction | `speed` first, ε into `tune` | a new initiative `speed` makes nodes cheaper with the search unchanged; its plan 1 (profile-guided build) runs before `tune` plan 1, which adds ε as a tenth constant; amends `PD4`, `PD27` |
| PD29 | Direction | Decomposed proving for the openings | `openings` proves through a manager, a top tree on disk and bounded jobs over a disk-indexed proof store, joined into one root `.pvr`; an opt-in path, default search and correctness rules unchanged; amends the `openings` non-goals |

## PD1 — Reference and goal metric

**Resolution (2026-11-24).** The reference is the latest provari release,
built from source at a pinned commit, with the learned guide, tablebases and
`--threads N`. Both sides run with the same `N`, host, session, memory and
tablebases. The goal factor is the geomean of candidate/reference wall over
the claimed `strong` cells; a `held-out` set is never tuned on and must not
get worse. The provari `--guide hand`, 1-thread column stays as a guard.
Supersedes `D2` (pin) and `D6` (set and metric).
**Why.** The PRD's milestone is full-feature provari; equal threads makes the
claim algorithmic, not a core count. Three hand-selected cells cannot tell a
general lever from a lucky one (atomi's held-out lesson).
**Consequences.** `foundation` re-pins the oracle and defines `strong`,
`held-out` and `N` in `bench.md`. Earlier rows are not rewritten.
Amended by `PD12` (pin) and `PD13` (`N`).
Amended by `PD16`.

## PD2 — Determinism

**Resolution (2026-11-24).** At `--threads 1` the same binary, position and
configuration give identical counters, and proof collection, logging and
configuration plumbing never change the trajectory. At `--threads N > 1`
counters may vary; a claim needs both checkers, and a performance reading
needs repeats with spread. Narrows `D8`.
**Why.** Deterministic parallel search would cost the speed threads buy.
**Consequences.** Every mechanism measurement and regression fixture runs at
1 thread; threaded code keeps the 1-thread path byte-identical.

## PD3 — Output channels

**Resolution (2026-11-24).** stdout carries only the result (text, or one
JSON line with `--json`). stderr carries human-readable logs: errors,
warnings, progress. Verbosity via `--log LEVEL`, `-q`, `-v` and the config.
**Why.** Drivers and pipes parse stdout; progress there would break them.

## PD4 — Sequencing

**Resolution (2026-11-24).** Open `foundation` first: configuration, logging,
typed errors, module split, checker isolation and bench v2, with no search
change. Then `guided`, `parallel`, `proof-db`, and the opening milestones.
`docs/notes/ideas.md` is the input, not the plan.
**Why.** Every later initiative rewrites the large search modules; doing it
once, under identical counters, is cheaper than per initiative.

## PD5 — Scope

**Resolution (2026-11-24).** Product scope adds a learned guide, tablebases,
parallel search and a proof database. Out: web frontend, UCI, draw/loss
proofs, unless a milestone needs them. Supersedes `D7` and the `movegen`
non-goals.

## PD6 — Claims and formats

**Resolution (2026-11-24).** `D4` and `D9` carry forward unchanged. provari's
compact `.pvr` v1 stays the claim and exchange format (`D5`). The proof
database is an internal store that exports `.pvr`; a store entry is never a
claim. A milestone proof too large for either checker is a blocker to solve,
not a reason to skip a checker.

## PD7 — Audits

**Resolution (2026-11-24).** Kill reviews end. Three audits replace them:
code/architecture, documentation, workflow; triggers and checklists are in
[`workflow.md`](workflow.md#audits). Findings become backlog items or
decisions.
**Why.** Owner: kill reviews brought no benefit; the PRD asks for regular
audits of these three subjects.

## PD8 — Roles and git authority

**Resolution (2026-11-24).** AI writes all code and docs, tests, reviews,
proposes and consults. The owner sets goals and priorities, provides sensors
(hosts, releases, review) and commits; agents use read-only `git`.

## PD9 — Configuration and CLI

**Resolution (2026-11-24).** `clap` (derive) parses flags; `serde` + `toml`
read `--config FILE`. Precedence default < file < flag. Each command has one
typed, validated config built at the edge; the library never reads flags,
files or the environment. Unknown keys are errors.
**Why.** FR1, with GPL-compatible, widely used crates instead of a growing
hand parser.

## PD10 — Error model

**Resolution (2026-11-24).** Each layer has its own error enum
(`std::error::Error` + `Display`); `String` errors are retired. Only the
binary maps errors to exit codes and messages. Writes are atomic (temporary
file + rename).

## PD11 — Documentation structure

**Resolution (2026-11-24).** Standing documents live in `docs/`:
`product.md`, `decisions.md`, `architecture.md`, `guidelines.md`,
`workflow.md`, `gotchas.md`, `bench.md`, `proof-format.md`. Status lives only
in `docs/plans/README.md` and each `initiative.md`. Supersedes `D12`.

## PD12 — Reference pin and proof format

**Resolution (2026-11-30).** provari `v0.6.0` (tagged 2026-11-30) writes
`.pvr` v2, no longer reads v1 and drops `--features bundled`. Reference and
veto stay at `v0.5.0`; v1 stays the claim format (`D5`). An owner-triggered
re-pin plan, not before 2026-12-07 (seven-day rule), measures the release
against `v0.5.0` on matched `strong` and decides v2 for encoder and checker.
Re-pin plan superseded by `PD17`.
**Why.** A day-one re-pin would block `guided` on a format port; the Atomic
network and model digests are unchanged.

## PD13 — Threads for `beat-provari`

**Resolution (2026-11-30).** `beat-provari` rows run both sides at
`--threads 1`; the calibration rule, which never proved a cell on report 1's
host, is suspended for them. Amends `PD1` and `PD4`.
**Why.** Owner: an algorithmic claim first.
**Consequences.** `parallel` serves `nf3-d6`/`start`. The `guided` port
closes the matched gap; `< 1.0` needs a lever beyond it.
Amended by `PD16`.

## PD14 — `foundation` carry-overs

**Resolution (2026-11-30).** Audits 2 and 4: (W2) refactor gates in
`workflow.md`; (W1) reports state elapsed time; (C1) an oversized file is
split by the first plan that changes it, `table`/`proofs` by `parallel`;
(C2) `guided` plan 1 pins `serde_json`. `goal-v1` books factors for a
candidate without tablebases: its proofs carry no tablebase verdict.

## PD15 — Crate naming

**Resolution (2026-11-30).** Cargo refuses a package name that starts with a
digit, so a crate name is a letter prefix plus the repository string,
lowercased and **verbatim**: `atomic-470m1`, `atomic-470m1-check`,
`atomic-470m1-app` (kebab package, snake lib). `atomi` is never a prefix: it
is the upstream project's name, and `atomi-*` would claim its identity in
provenance and greps. Carried as item `C3`, executed by `guided` plan 2 (the
`C1`/`C2` pattern).
**Why.** `atomic470mi` spells the repository with an `i` it never had; the
`1 -> i` substitution was never needed, since `atomic470m1` starts with a
letter and is legal.
**Consequences.** Live docs and the name guards follow; historical plans,
reports, audits and measurements are not rewritten (`MD4`). Future crates
(`store`, `search`) keep the prefix and the verbatim string.

## PD16 — Best against best

**Resolution (2026-12-01).** The product compares best provari with best
`470MI` on one host and session, under shared limits: 192 MB per search
(threads share it), the 3-4-5 tablebases available to both, the 10 s cap.
provari runs its best configuration, chosen once by a pre-registered,
reference-only grid (`guided` `G12`) and frozen with the pin; `470MI` runs
its default settings, with no flags. Two scores: **single-thread** — both
sides at `--threads 1`, reference the `goal-v1` command unless `G12` finds a
faster one-thread configuration (then a new entry) — and **multi-thread** —
the reference at its chosen `N <= P`, `470MI` at its defaults. The goal
`<= 0.5` applies to the multi-thread score; `beat-provari` is the
single-thread score `< 1.0`. A milestone counts only with default settings;
an opt-in stack is shown beside it. Amends `PD1` (equal threads) and `PD13`.
**Why.** Owner: best against best is the precise form of "fastest prover";
the single-thread score keeps the algorithmic claim. Choosing provari's
fastest configuration can only make our target harder.
**Consequences.** A scoreboard heads `bench.md`; the `N` calibration rule is
superseded by the `G12` grid; `guided` gains a default switch (`G11`); a set
`best-v1` comes with `G12`.

## PD17 — Reference frozen at `v0.5.0`

**Resolution (2026-12-01).** Reference and veto stay at provari `v0.5.0`
(`b87d179`) and `.pvr` v1, with no date. An upgrade is an owner-triggered
plan, made when wanted or needed. Supersedes `PD12`'s re-pin plan; `PD12`'s
facts about `v0.6.0` stand.
**Why.** Owner: a stable reference and claim format over tracking releases.
**Consequences.** Scores name `v0.5.0`. If a later release is faster, they
overstate the product claim; a provari-only timing of that release sizes the
gap and is optional.

## PD18 — Owner interface

**Resolution (2026-12-02).** Every owner question and decision carries a
level: Goal, Direction or Detail. The owner decides Goal and Direction; the
AI decides Detail, records it, and the owner may veto. Reports and session
closes open with a five-line owner summary in plain words;
[`plans/README.md`](plans/README.md) is the owner's dashboard with one
headline number; a ruler change is a Goal re-baseline; plan sessions open
with a goal readback; goal changes wait for an initiative boundary unless
the owner overrides; kickoff prompts carry intent only. Rules in
[`workflow.md`](workflow.md#owner-interface), terms in the
[glossary](bench.md#glossary). The index's level column was added with this
entry; no resolution changed.
**Why.** Owner: reports took too long to understand, owner decisions were
too low-level and unranked, prose was too technical, and owner and AI
understood the goal differently. Evidence: plans filled the 8 KB budget to
within 0.3%; status "lines" reached ~900 characters; the tracked number
moved 1.592 -> 2.837 by a change of reference and candidate setting, not of
product; five goal changes in 15 days; AI-written kickoff prompts returned
AI detail as owner intent.
**Consequences.** `guided` report 8 gains an owner summary as the trial
(added on top, body unchanged). The documentation audit checks summaries,
dashboard and glossary; the workflow audit checks question levels.

## PD19 — No fixed bench host

**Resolution (2026-12-02).** No host is the bench host. Every measuring
session first probes its machine (architecture, CPU model and vector
features, `nproc` and CPU quota, memory, governor, container name) and
records it in `env.json`. A score holds only on the host it was read on.
When a plan's host differs from that of the scoreboard line it compares
against, the plan re-reads that line on its own host before any lever, and
the owner summary says "re-baselined: host A -> host B"; this is
pre-authorised, not an owner question. The prover makes no build-time CPU
assumption: product builds keep Rust's default target, and CPU-specific
code needs run-time feature detection, a portable fallback and bit-identical
results. A lever is chosen on the host present; its report names the CPU
families it did not measure. `best-v1`'s configuration stays frozen
(`PD16`); a host with `P != 4` says so beside the multi-thread score.
Amends `PD16` ("one host").
**Why.** Owner: we can never be sure about the host. `guided` plan 10 ran on
x86_64 instead of the planned aarch64, and its per-node gap read 1.97–2.56x
there against 1.63–1.89x on aarch64, so a score carried across hosts misleads.
**Consequences.** The scoreboard and dashboard name each score's host; the
open bench-host question is withdrawn; `-C target-cpu` builds stay
diagnostics, never product rows.

## PD20 — Memo default

**Resolution (2026-12-06).** The learned guide's automatic memo is 1 MB when
the proof share has a surplus above `proofs_needed`, else 0. `--memo` keeps
its explicit override and 0 turns it off; the table stays 128 MB at the
192 MB canonical budget.
**Why.** The NEON/dotprod kernels made the network cheap enough that the
32 MB memo's cache misses cost more than its saved work: `--memo 1` reads
0.964 of `--memo 32` on four cells with identical trees, and the product row
moves 1.0919 -> 1.0698. A 1 MB memo keeps most hits (plan16 census).
**Consequences.** The `--memo` flag and its clamp are unchanged; the auto
path's tests pin 192/10, 192/30, 192/60, 64 and 16 MB. A later plan may test
a larger memo per host; it is a bench event, never a silent default.

## PD21 — Table size and the hand guard

**Resolution (2026-12-06).** Owner answer to the Goal question in report16,
confirmed at the plan17 execution kickoff: a table-size change is a tree
change, and its hand guard is wall `<= 1.05` with claims accepted;
"counters and proof bytes identical" no longer applies to a table row. The
144 MB auto split was implemented, measured and **not adopted**: the strong
20 read 1.0049 against a same-session 128 MB baseline (0.970 on cells of
0.3 s or more, but 1.16-1.30 on sub-0.2 s cells), and the hand guard read
1.0654. The product table stays 128 MB at the 192 MB budget.
**Why.** A forced 144 MB table cuts `1afa` model nodes 2.396M -> 1.884M and
wall 5.37 -> 4.18 s, but the larger table also adds a fixed cost that the
short strong cells pay; the guard exists to catch slowdowns, not to freeze
the tree, and it did catch one.
**Consequences.** PD20's table clause stands. `split`/`plan` are unchanged
and their tests pin 192/10, 192/30, 192/60, 128/10, 64 and 16 MB. A future
table plan must first remove or measure the short-search cost, and may use
the wall/claims guard granted here.
**Re-measured (2026-12-06, [report17a](plans/guided/report17a.md)).** The
short-search cost was not reproducible: the same plan17 binaries read strong
0.9776 (5 repeats) and guard 1.0105. The tree win is mostly the flat index; a
128 MB flat-index build fails the guard (1.1283), so the 16 MB is what keeps
`db6a` inside it. No adoption yet; a short retry plan is next.

**Retried and still not adopted (2026-12-06, [report18](plans/guided/report18.md)).**
Approved at the plan18 execution kickoff, the 16 MB split was re-applied and
measured with the row-grade wall driver over 5 interleaved repeats: the `goal-v1` strong 20 read **0.9901** against a
same-session 128 MB baseline, 0.0001 over the pre-registered `<= 0.99`, so
the split was reverted and no row was booked. Coverage did not fall (20/20
vs 19/20), every claim (14/14) passed both checkers, held-out read 0.9981 and
the hand guard 1.0178. plan17a's 0.9776 was the binary's internal `ms`, not
wall; on the wall the lever is ~1%. The short-search stall is reproducible:
`4445` (0.09 s) pays 40-55 ms on 2 of 5 runs with identical counters, and the
other 13 claimed cells read 0.9716. The product table stays 128 MB; the next
table plan must remove that stall first.

## PD22 — Measurement tools

**Resolution (2026-12-07).** Owner answer (Direction) at the plan 21
kickoff: build the measurement tools first as their own plan, then the
longer-mate work as plan 22, and bind later sessions with a reuse rule.
Before writing a measuring script, a session checks `bench/` and `scripts/`
([`bench/README.md`](../bench/README.md)) and extends a tool rather than
copying a plan's script; a second copy is promoted to a tool with a test and
a README row; a one-off says why no tool fits. Tools never book a row or
claim a win: `run_bench.py` alone books rows, and keep-rule A/Bs stay
`run_bench.py --baseline-bin`.
**Why.** Guided plans 10-20 each rewrote the same build, same-tree,
short-A/B and census scripts ([plan21](plans/guided/plan21.md)). Plan 21's
tools reproduced every reading they replace
([report21](plans/guided/report21.md)).
**Consequences.** The rule lives in [`workflow.md`](workflow.md#measurements)
and `AGENTS.md`. The tree golden is versioned: a plan that deliberately
changes the tree writes the next `bench/golden/tree-vN.json` from its own
run. Each tool lists its blind spots in its docstring, so a later plan can
question the method instead of inheriting it.

## PD23 — Park `guided`, `parallel` next

**Resolution (2026-12-07).** Owner answer (Direction) to the question whether
`guided` had become a micro-optimisation loop: `guided` is parked at the
single-thread score 1.0477 (20/20), not closed; plan 23 (the 144 MB table
retry) is dropped; the next initiative is `parallel`. `guided` resumes through
one plan only: a cold first pass with a proof-length cap, kept only if the
strong-20 A/B reads `<= 0.95`, a bar that crosses 1.0 on its own; a miss
closes L4. Amends `PD4` and `PD13`'s consequence: `parallel` also serves the
multi-thread score, not only the opening milestones. The product goal, the
milestones and the rulers are unchanged; `beat-provari` stays open and unmet.
**Why.** Of plans 16–22 two were adopted, three missed their bars at about
this host's noise (the A/A read 1.0042 once) and two changed no product code.
Report 22 shows our search is the reference's algorithm with its numbers, so
the census ceiling is about 0.99 (1.0095 one class removed, 0.9879 both),
reachable only by stacking ~1% levers. The goal is the multi-thread score,
1.519 against 0.5, and provari's best on that host is one thread (plan 8); an
early probe read 2.6–3.3x from 4 threads on provari's own search
([`notes/ideas.md`](notes/ideas.md)), an estimate, not our measurement.
**Consequences.** `guided`'s done definition stands; its closure waits until
it resumes or is stopped. Table-size work waits for `parallel`'s shared table.
Whether the default thread count changes, and how that meets the
`--threads 1` determinism rule, is a Goal question for `parallel`'s opening
plan. Its candidate first experiment: a shared table and proofs at
`--threads 2`, stopped if `deep-win` is not below 0.75x of its one-thread wall.

## PD24 — All cores by default

**Resolution (2026-12-08).** Owner answer (Goal) to question 1: `parallel`
plan 2 makes `prove` use the machine's available cores by default
(`available_parallelism`, at most 64). `--threads 1` stays the exact
one-thread search; every one-thread instrument, test and row names it. The
single-thread score runs `470MI` defaults with `--threads 1`; the
multi-thread score runs plain defaults. Narrows `PD2`'s consequence:
threaded runs are the product default, and they are claimed by both
checkers and read by stall counts beside medians.
**Why.** `--threads 4` read 0.386 against the goal's 0.5 (report 1). The
`18985` stall that held the switch back is the search's own: at one thread,
3 of 10 seeds find no win in 10 s, and provari fails 2 of 10
([probe](plans/parallel/measurements/plan2/probe/README.md)). Fixing it is
not a threading change.
**Consequences.** The detour is a candidate for `guided`'s re-entry or its
own initiative, not a `parallel` item. Plan 2 reverts the default to 1 if
its correctness, score or stall gates miss. Question 2 keeps its default:
`m1t` stays the ruler, with the equal-threads line beside it.

## PD25 — The goal ruler stays `m1t`

**Resolution (2026-12-08).** Question 2 (Goal, open since `parallel` plan 1)
was not answered through plan 3, so its stated default is recorded, as was
done for plan 19's question: the multi-thread score's reference stays
provari's best configuration from the `G12` grid, `m1t`, frozen (`PD16`,
`PD17`); every multi-thread reading states the equal-threads lines (provari
`m4t`, and `m8t` where the host has 8 cores, against `470MI` at the same
count) beside it, never as the score.
**Why.** provari's threaded times vary too much to be a reference (plan 8's
grid; 10 of 24 cells unstable at 4 threads in plan 2, 9 of 24 in plan 3).
Readings so far: 0.8887 and 0.9737 against `m4t` (4-core and 8-core
hosts), 0.8667 against `m8t`.
**Consequences.** A later answer from the owner supersedes this entry
with a new one. Whether the ruler should fix a core count is part of the
next-goal question (report 3, option b).

## PD26 — Close `guided`, open `solo`

**Resolution (2026-12-08).** Owner answers after `parallel`'s closure:
question 3 (Goal), keep the goal and work on the one-thread milestone next;
question 4 (Direction), close `guided` and open `solo` for it. `guided`
closes with its goal partly met: the port and the default are done, and its
gates 3 and 4 (the milestone) move to `solo` unchanged. The closure cites
audits 5 and 6, run on the same tree that day, and runs only the workflow
audit (audit 8): a one-time exception to the closure rule in
[`workflow.md`](workflow.md#initiatives). `solo`'s first plan changes no
product code and builds a cost table of both programs on one host; if its
levers cannot together reach below 1.0, `solo` parks and `proof-db` is
recommended.
**Why.** Split from the booked rows, the 12 long positions read 1.14 on
three hosts: a node ratio of 1.06–1.08 times a time per node of 1.06–1.08
([report22a](plans/guided/report22a.md)). The re-entry lever touches only
the first, and `PD23`'s 0.95 bar no longer crosses 1.0 from 1.0828. The
second sits across the rules layer, the guide, the numbers and the table,
not in the guide alone.
**Consequences.** `PD23`'s single re-entry plan is not run; L4 and L5 are
candidate levers in `solo`. Amends `PD4`: `solo` before `proof-db`. The
goal, the milestones and the rulers are unchanged; no goal-change row.

## PD27 — `tune` before `proof-db`

**Resolution (2026-12-09).** Owner answer to question 15 (Goal) after a
consultation on `atomic_solver`'s `tune`: the next milestone stays
`proof-db`, preceded (Direction) by a new initiative `tune` that probes the
nine starting-number constants our search inherited from provari. Its
plan 1 changes no product code; a GO adds one adoption plan, FLAT or
ROUGH closes `tune`.
**Why.** Our search equals provari's up to exact ties (guided plan 22), so
the constants were never fitted to our tree; they are the one lever that
can make it smaller by design rather than by tie luck. `atomic_solver`'s
`tune` shipped only an optimizer interface, and its tuned set was never
adopted or read on held-out cells.
**Consequences.** Amends `PD4`: `tune` before `proof-db`. The goal,
milestones and rulers are unchanged; no goal-change row. `ideas.md` §5b's
surface, the hand evaluation, is superseded: it now drives only the guard.

## PD28 — `speed` first, ε into `tune`

**Resolution (2026-12-09).** Owner answer (Direction) to the performance
review: open `speed`, whose levers keep counters and `.pvr` bytes at
`--threads 1` and cut the time per node; its plan 1, a profile-guided
build, runs before `tune` plan 1. `tune` T1 probes ε, the 1+ε rule's
divisor (shipped 8), beside the nine starting-number constants. Weak
proof numbers are closed (2.2x the nodes).
**Why.** The probe read the profile-guided build at 0.904 on the long
positions with an identical tree, more than `tune`'s GO estimate; ε at
divisor 4 read 0.979 nodes on seeds 1–3, inside the seed spread
([`speed` probe](plans/speed/measurements/probe/README.md)).
**Consequences.** Amends `PD4` and `PD27`: `speed` plan 1, then `tune`
plan 1, then `speed`'s later plans and `tune` T2 by their results, then
`proof-db`. `tune` reads counters only, which `speed` never moves, so the
two do not disturb each other. The goal, milestones and rulers are
unchanged; no goal-change row.

## PD29 — Decomposed proving for the openings

**Resolution (2026-12-18).** Owner answer (Direction): `openings` proves
`nf3-d6` and `start` by decomposed proving. A manager keeps a top tree on
disk, with proof and disproof numbers per leaf, and gives its most promising
leaves to bounded `prove` jobs; jobs share a disk-indexed proof store; the
root `.pvr` is joined through the store and claimed only when both checkers
accept it. Plan 4 as drafted (run `nf3-d6` on warm segments until it
proves) is replaced by a feasibility probe.
**Why.** A full proof table ends a run, and proofs cannot be dropped one by
one without risking wrong lengths. Warm segments do not lift the ceiling:
opening a store loads every fact into RAM (an estimated 70–94 bytes against
12 in the proof table), and no position has been shown to prove across
chained segments. Plan 1 found no finite solve estimate, and a manager's
leaf counts give the first progress measure.
**Consequences.** Amends the `openings` non-goals: the manager and jobs are
an opt-in search path, and several processes may run jobs on one host;
`prove` without the new options, `.pvr`/JSONL, the rules layer and the
checkers' rules stay unchanged, and only the checker's capacity limits may
be raised, with `provari check` still the veto. Items O7–O10 are added. The
parity rule against a new formulation bound only that closed initiative.
The goal, milestones and rulers are unchanged; no goal-change row.

## Carried forward from closed initiatives

| Decision | Still binding |
| --- | --- |
| `D1`, `D10` | licence, copying and provenance |
| `D4`, `D9` | checker independence (shakmaty only) and claim protocol |
| `D5` | `.pvr` v1 and JSONL; move order is part of the format |
| `MD5` | the rules hot path calls `atomic-movegen` directly; conversions only at edges |
| `MD9` | `unsafe-optimizations` stays guarded by `make unsafe-feature` |
| `M7` | upstream `atomic-movegen` asks go in `wishlistN.md`; releases are integrated by owner-triggered plans |
