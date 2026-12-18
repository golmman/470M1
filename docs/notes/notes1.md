## Context

Our last try to build the fastest atomic chess win-prover was `https://github.com/golmman/atomi`.
Our current assessment is that we can't close the T_5 gap within a reasonable amount of effort. So here is my plan to move forward.

Start from scratch in a new repository (this repo, `470M1`) with GPL-3.0 license.

That way we can copy freely from

- https://github.com/aiorla/provari
- https://github.com/golmman/atomi
- https://github.com/golmman/atomic_solver

and achieve parity with provaris wall times, then improve further by adopting ideas from atomi and atomic_solver.

The planning process and structure of atomi and atomic_solver proved to be fruitful, so i propose adopting the best ideas, e.g. initiative structure, decisions, history, gotchas etc.

In particular i like to have:

**bench.md**

- similar to atomis `docs/plans/prover/bench.md`
- independent of initiative
- focus on the "Ledger" table

**Initiatives**

- `parity`
  - pure win prover and checker with cli based on provari
  - goal: wall times <= provari
  - no web frontend
  - sub-goals and non-goals similar to the `prover` initiative of `atomi`
- `movegen`
  - goal: replace `shakmaty` with `atomic-movegen`
  - started after `parity` is finished

## Task

Your task is build only the documentational scaffolding now, no coding in this session.
Get a thorough understanding of provari, atomi, atomic_solver and then
set up the directory and file structure, add the initiatives, add the first plans in the `parity` initiative, add an AGENTS.md, etc.

---

Bookkeeping/Brainstorming session, no code changes.

Note that we own `atomic-movegen`, i.e. if needed we can propose changes.
Wishlists of changes should be added as `wishlistN.md` files in the `movegen` initative. integration of new releases is triggered by the owner and follows the usual `planN.md` and `reportN.md` cycle.
If this was not known we should add it to the `AGENTS.md` or `movegen` initiative file.

---

Note that the items of `docs/plans/movegen/wishlist1.md` have been added upstream and `atomic-movegen` is now at version `2.9.0`.
Check the changelog then draft the first plan in the initiative.

---

Plan session. Read AGENTS.md, docs/plans/movegen/{initiative,report1,rules-surface}.md and tests/differential.rs. Write docs/plans/movegen/plan2.md (<= 8 KB) to fix the en-passant immediate-explosion gap in moves::exploding_capture and Mover::exposes, starting from FEN "8/6kp/8/6P1/8/8/8/K7 b - - 0 1" move h7h5 witness g5h6. Include the differential harness, checker/veto gates and a same-session 10 s bench row; no adapter and no key-table change. Run only read-only probes; do not implement.

---

open decisions?

---

1. Movegen Goal: Replace shakmaty completely with not negative impact on performance; Stretch goal: improve overall performance
2. Use atomic-movegen current keys if more performant. If not, formulate a wishlist so atomic-movegen can adopt shakmaty's keys. In the end we want only atomic-movegen but faster than shakmaty.
3. Option B
4. the name `470MI` is final

---

Plan session for movegen: profile the M1 adapter against the stored plan 2 binary, identify the per-node regression in pseudo_legal, legal and effect, and propose the smallest measured fix that brings the 10 s row back to <= 1.0.

---

Decisions:
1B
3B

I don't understand Decision 2 as stated.
I want clean and performant code, no extra adapter. If that means `atomic-movegen` needs to adapt then we put this into a wishlist.

---

Decision 2: B
Decision A: yes
Decision B: B
Decision C: B

Let's do the "Patch atomic-movegen locally in /tmp" first though

---

Please analyze: why is it so hard to replace `shakmaty` with `atomic-movegen` without losing performance?
What can we do to succeed with both goals?

---

Read docs/plans/movegen/report8.md , decisions.md ( MD7 ) and hot-path-audit.md . Plan 9: measure the evasion-mask prototype ( /tmp/mg-ev shape: per-node block mask between the king and a single sliding checker, castling rejected in check) and atomic-movegen/unsafe-optimizations on core , easy-win and deep-win with three interleaved perf sta t -e instructions:u pairs each on the bench host. If the mask clears 0.31e9 on core with identical counters and .p vr , write wishlist3.md W10 (evasion-aware LegalityContext ) and a dated MD8 reopening MD7 ; record the unsafe-feature result for an owner decision.

---

Read docs/plans/movegen/plan9.md and measurements/plan9/README.md . On c90face26537 , run python3 docs/plans/move gen/measurements/plan9/run_plan9.py (with /tmp/470M1-oracle built). Apply plan 9's Phase B rule to the result: on release, write wishlist3.md W10 and a dated MD8 ; otherwise record the MD7 note. Record the uo result for an owner decision and write report9.md ; run make test before and after.

---

Please add a short note in the AGENTS.md: after writing a report, the session summary should repeat the plans goal and use

---

The asks of `docs/plans/movegen/wishlist3.md` were released in `atomic-movegen` version 2.11.0.
Check the changelog and draft a plan for adoption.

---

Last session we finished with `docs/plans/movegen/report10.md`.
Let's draft a plan to check `unsafe-optimizations`.

---

Perform a thorough code clean up.

---

Run one counted split of the proof-export walk in 470MI: using a scratch tree (no src/ edit), instrument format::prove's candidate loop, wins_in_two, judge, and the movegen calls they pay, then measure core with prove --seconds 10 --memory 192 --seed 0 --proofs. Pre-register the rule: if ≥0.31e9 of the 0.770e9 export delta is re-derivable work (proof-table answers or positions already proven in the walk), propose one encoder plan with byte-identical .pvr, identical counters and 9/9 accepted; otherwise report that the cost is the MD7 residual and recommend closing movegen with the dated miss. Read docs/plans/movegen/kill-review1.md, report12.md and measurements/kill-review1/ first; do not change the atomic-movegen pin.

---

Brainstorming session.

Propose future initiative we can work on to improve this project.

Here are some ideas

- parallel - node throughput by parallelity
- nnue - tree size reduction via neural net evaluations
- tb - tree size reduction via table bases
- proofdb - proof export inspired by `atomic_solver`
- tt - transposition table improvements like bucketing, salts, etc.
- perf - raw performance profiling and optimizations

Look at `atomic_solver`, `atomi` and `provari` for more ideas and come up with your own suggestions.

---

Last session we brainstormed upcoming initatives and produced this list of ideas: `docs/notes/ideas.md`.

I'd like and amendment to section 5: introducing tt salts was a game changer for `atomic_solver`. I agree with the current priority though.
Then i think the idea of the `tune` initiative of `atomic_solver` might also be interesting for us.

---

Documentation Session. No code changes.

**Context**

We finished the `movegen` and `parity` initiatives and compiled a list of upcoming initiative ideas in `docs/notes/ideas.md`.
I wrote a short product requirements document in order to make my intent more precise and provide guidance for the a solid architecture.

**Task**

Align the existing documentation with the given requirements and build architecture and code guidelines accordingly.
If there are load bearing questions or decisions to be made, let's discuss them.

**PRD**

- purpose and scope
  - build the fastest win prover
  - the goal is moving: for now twice as fast as `provari`
- functional requirements
  - configurabilty via cli and config-file
  - robust error handling
  - human readable stdout logging
    - error logs
    - iterative deepening / progress logs
- milestones
  - faster (wall-time) than full-feature provari (nnue, parallel, etc. all activated)
  - continuous building of a proof database similar to `atomic_solver`
  - proof that from the starting position g1f3 d7d6 is won for white
  - proof the starting position is won for white
- non-functional goals
  - maintainability
    - SOLID principles
    - reduced coupling, increased cohesion
    - achieved via regular audits
      - code and architecture
      - documentation
      - workflow
  - performance
    - wall time
    - search tree size
    - nodes per second (secondary)
  - testability
    - test pyramid
    - independent tools (e.g. cargo tests) for verifications
    - cli flags and options
  - clean documentation
    - reduced verbosity
    - reduced redundancy
  - robust workflow
    - agile approach, goals may change, change must be documented though
    - milestones can be completed via initiatives
    - initiatives have a clear goal
    - initiative goals are achieved by implementing plans
    - implementation concludes with an implementation report
- interaction requirements
  - ai driven development
    - ai writes all the code and documentation
    - ai does all testing and reviews
    - ai proposes changes and provides consultation
    - owner provides guides and sensors

---

- abandon "kill reviews"? I see no benefit.

---

Plan session for foundation . Read AGENTS.md , docs/product.md , docs/decisions.md (PD1, PD2), docs/bench.md and docs/plans/foundation/initiative.md . Write docs/plans/foundation/plan1.md (≤ 8 KB) for item F1, Bench v2: pin the latest provari release (commit, network/model SHA-256, licence, PROVENANCE.md row); define the full-feature reference command (learned guide, tablebase set, --threads N , memory, canonical cap) and how N is chosen per host; pre-register the strong selection rule over corpus-v1 + provari's high200 , and a held-out set; specify the driver changes and the bench.md sections; and plan the first same-session row of the current product against the new column, with the hand guard row alongside. Run only read-only probes.

---

Audit the `pub(super)` surface added by `foundation` plans 5–6.

---

Implement audit1 F1–F2: remove the 11 unnecessary `pub(super)` markers in `src/dfpn/{expand,simulate,memory,tick,record}.rs`, run `cargo test`, verify no API or counter change, and update the `mod.rs/report` wording.

---

execute the F7 closure for foundation: run the code/architecture, documentation and workflow audits per docs/workflow.md, write docs/audits/ findings, close foundation with a report, update docs/plans/README.md and initiative.md; do not change code except audit fixes approved by the findings.

---

Last sessions we finished the `foundation` initiative and executed several audits.
Help me with the open decisions and the next steps.

---

Plan session: open initiative `guided` in `docs/plans/guided/` (serves `beat-provari` , `PD13` : N = 1). Read `AGENTS.md`, `docs/product.md`, `docs/decisions.md` (PD1, PD12–PD14), `docs/bench.md`, `docs/plans/foundation/report1.md` and `docs/notes/ideas.md` §1. Write `initiative.md` (goal, done definition with matched-v1/ goal-v1 gates at N = 1, non-goals, items, risks, including the lever needed beyond the port to get below 1.0) and `plan1.md` (≤ 8 KB): licence/provenance take-list for provari `v0.5.0` `model.rs` + first-layer NNUE with the `3d76258c…` / `51be8f47…` data digests; `--guide model` as an opt-in `Guide` implementation with `--guide hand` byte-identical; pin `serde_json`; driver tests; the first held-out measurement; gates pre-registered (both checkers, counters at 1 thread, matched-v1 strong coverage and geomean). Read-only probes only; the report states elapsed time.

---

The name of the repository is `470M1` which is leet-speak for ATOMI, `atomi` is the repo this is derived from. I know crate names must not begin with numbers so we prefixed it with `atomic` in `crates/atomic470mi/` and `crates/atomic470mi-check/` but replacing the `1` with an `i` is not a clean name derivation.
I want the crate name to stay true to the repository name so we should rename it. Let's use this chance to think about the prefix as well: propose some names.
Then let's think about where to draft a plan for this change.

---

I need an easy way to check the current progress. For e.g. `guided` i am not sure which numbers we are aiming for.

So I propose a new `bench.md` structure:

- `docs/bench.md` is the "global" bench: "full-feature provari" is measured as `1.0`
  - we need to clarify first what "full-feature provari" means: e.g. 4 threads, 192MB tt, other options chosen to minimize wall times
- `bench.md` per initiative (where applicable): set `1.0` as the provari measurement of the intended goal, e.g.:
  - for `movegen` this would be the measurement of provari with `--guide hand`
  - for `guided` this would be the measurement of provari with `--guide model`
  - for `foundation` we don't need a `bench.md` since wall-time reduction is not a primary goal

Any objections? Propose an alternative if you see a better way.

---

I would decide like this:

1. "Best provari against best 470MI" is the more precise formulation.
2. scoreboard yes, plan not now, let's finish the discussion first
3. no, too much redundancy

What would be your recommendations?

Please also give an example of the proposed scoreboard, i find your description hard to grasp.

---

Recommendations 1-6: mostly agreed, i follow your proposals here
minor exceptions/proposals:

- the update to v0.6.0: let's freeze at v0.5.0 and an upgraded is deliberately planned if wanted or needed
- "best provari against best 470M1": maybe we should have a single-thread score and a multi-thread score?

---

We observe recurring challenges with the collaboration between human and ai:

- human does not understand reports and outcomes in a reasonable amount of effort
- decisions given to humans to decide are sometimes too low-level
- low-level and high-level decisions are mixed and the level of importance is not communicated
- ai produces verbose documentation and descriptions, sometimes too technical for humans
- moving flagpole: humans and ai have different understanding of the goals

Can we improve human collaboration via engagement rules, expectations management, etc.?
Can we improve ai collaboration with improved context management (AGENTS.md) etc.?
Is https://www.slopmanifesto.com/ helpful?

---

Last session we finished with `docs/plans/guided/report9.md`.

My understanding:

- `guided` goal says we want to have wall-time parity with provari
- currently `470MI` takes 1.58x `provari`'s time

My questions:
Why is provari faster?
Why is the recommendation to start `parallel` instead of working on wall-time parity?

---

Analyze the plans and reports: are we missing tools for recurring tasks?
Should we add a `tools` initiative which adds e.g. `examples/` that can be used for upcoming work?

---

I am worried we are in a micro-optimisation loop in `guided`. Should we leave it as is for now and come back later?

---

We spent a lot of work on trying to get parallelisation into `atomic_solver`, all attempts failed.
Why does it work in `470MI` and not in `atomic_solver`?

---

Before we start with the `proofdb` or `tune` initiatives i want you to investigate missed performance opportunities.

- don't shy away from proposed algorithm changes.
- Look at `atomi` and `atomic_solver` for ideas
- Analyze where we can squeeze out more performance by optimizing `atomic-movgen`
- maybe a generalized profiling shows some opportunities
- feel free to propose other approaches as well

Let's put all findings on the table and decide if this warrants a new dedicated initiative.

---

Last session we finished with `docs/plans/speed/report4.md` and updated the PGO data.

The old PGO data was based on an apple m4 host, the new PGO is based on this machine (apple m1 host). Testing and development is done on different recurring host machines, mostly on 3 hosts: the m4 and the m1 but also an x86_64 machine.

Let's discuss the following questions to decide the direction of the upcoming tasks:

1. Should we store distinct PGOs of the different hosts instead of only one profile?
   1.1. If so, should we restore the old PGO which was based on the apple m4?
2. Should we revisit plan2 and plan3 with the updated profile?

---

Help me understand the difference between the goals of `nf3-d6` and `proofdb`.
`nf3-d6` would allow us to store a snapshot mid-check and later continue from there, whereas `proofdb` only aims at storing finished checks.
Right?

---

Please check if the most recent release of `provari` has a more efficient way to store proofs and if we could benefit for the `proofdb` initiative.

---

Execute proofdb B7 closure: run the three audits, write the closing report, and update status and warm/cold evidence.

---

I see `nf3-d6` as an intermediate towards solving the starting position where we will need checkpoints.

So i think we need:
* measurement and estimate of the size of this endevour
* resumable checkpoints
* interruptable runs
* statistics and inspection

What's your recommendation?

---

let's name the initiative `nf3_d6` though so we keep it aligned with rust's naming schema.

---

Help me understand the results of `docs/plans/openings/`.

Here is my understanding with an example:
1. we run a search on `nf3-d6` the first time with a 128mb limit
2. the tt memory limit is exceeded
3. a snapshot of roughly 128mb is created
4. memory is wiped
5. a new run is seeded with the existing snapshot(s)
6. search is continued with "warm" memory
7. memory runs full again
8. another snapshot of 128mb is created
9. this continues until we find a win or an interruption signal is received

