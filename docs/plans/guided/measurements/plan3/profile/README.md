# L3 profile (step 6, diagnostic)

Command: `valgrind --tool=callgrind target/release/470MI prove <core>
--guide model --evals 200000 --model data/model.json --network
data/network.nnue`, no `--json`. The binary was built with
`CARGO_PROFILE_RELEASE_DEBUG=1` for symbols; the profile is instructions, not
cache misses or wall.

Program total **499,909,491** instructions; `apportion.json` has the shares:

| Category | Ir | Share |
| --- | ---: | ---: |
| search, rules and app | 326,909,774 | 65.39% |
| dense stacks (`output_for`) | 66,191,995 | 13.24% |
| first layer (refresh/update/threats) | 47,854,666 | 9.57% |
| transform (`transform_for`) | 34,225,035 | 6.85% |
| model step and the two layer dots | 24,728,021 | 4.95% |

Guide inference is **34.61%** of the program, below the reframe's 60% line.
The blind spots are cache misses, branch misses and wall time; a `--json` run
also spends ~87% of its instructions hashing the network file.
