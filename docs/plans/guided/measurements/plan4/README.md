# `guided` plan4 evidence

One host (`237ca30af7ae`, container UTS name), one session 2026-11-30, cap
10 s, memory 192 MB per search, `N = 1` (`PD13`), seed 0. Reference provari
`v0.5.0` (`b87d179`) sha256 `3cd1a4ec…7118842`, from `/tmp` (tmpfs), as every
row's oracle. Baseline `git archive HEAD` (`a4c7f1b`) at
`/tmp/470M1-base-plan4`, binary sha256 `828b3d64…3a42` (plan 3's final tree).
Candidates: no-feature `cf99c426…c81d`, `--features bundled-data`
`ea18febc…0882` (73,577,168 B).

**Both row binaries live in `/tmp`.** An exec of the 73 MB bundled binary on
the repository's overlay filesystem costs ≈40 ms per run extra (page faults);
on tmpfs it costs ≈11.5 ms. The reference already lives in `/tmp`, so the
candidate was copied there for a symmetric image-paging cost. The overlay
reading is kept in `matched-model-strong-targetfs/` as a finding: it books
2.1441 instead of 1.5924. This is an OS/filesystem property, not a search or
loader difference.

| Directory | Reading |
| --- | --- |
| `baseline/` | HEAD: guard and model counters, mates and `.pvr` sha256 on the five cells; `--evals 1` floors (5.5 / 32.3 / 237.4 ms `none`/`model`/`model --json`) |
| `final/file/` | no-feature build: counters, mates and `.pvr` identical to `baseline/`; floors 5.2 / 30.0 / **29.7** ms — the digest is gone, the read is not |
| `final/bundled/` | bundled build, no path named: identical again; floors 4.8 / **10.7** / **11.0** ms |
| `hand-guard/` | old vs new `--guide hand`, 3 cells, 3 interleaved repeats: coverage 3/3, counters identical, geomean **1.0055** |
| `instructions/` | callgrind `core`, `--evals 200000 --guide hand`: 299,026,604 -> 299,046,715 (**+0.0067%**) |
| `matched-model-strong/` | the row: `matched-v1` strong, candidate model + `--candidate-bundled`; **19/20**, geomean **1.5924**, censored `1051b3d28a27` (bound 1.6309); 19/19 candidate claims accepted by both checkers, 19/19 reference proofs by `provari check` |
| `matched-model-held-out/` | fixed held-out 5 after strong: **5/5**, geomean **1.4607**, delta **−0.1317** vs strong |
| `decomposition-file-cand/` | candidate-only diagnostic, same session: the no-feature candidate (read, no digest) gives geomean **1.8292** against the same reference medians |
| `decomposition.json` | per-cell ref / bundled / file walls and both factors |
| `matched-model-strong-targetfs/` | the same row with the bundled candidate on overlay: **2.1441** — the page-fault finding, not the booked row |
| `census/` | callgrind function profile on `core` and `18985b7b1ff9`; the split of the search/rules/app share |
| `probe.py`, `timing.py` | the evidence helpers (counters/proofs, and the `--evals 1` floor) |

Row commands:

```
python3 bench/run_bench.py --mode row --set bench/sets/matched-v1.json \
  --guide model --threads 1 --candidate-guide model --candidate-bundled \
  --claim --bin /tmp/470MI-final-bundled --out .../matched-model-strong
python3 bench/run_bench.py ... --split held-out ... --out .../matched-model-held-out
```

The driver's `data_digests()` gates `network.nnue`/`model.json` for the
bundled candidate once per session; the candidate argv carries no
`--data-digest`, and `Runner.candidate` refuses one. `env.json` records both
digests beside `candidate_bundled: true`.
