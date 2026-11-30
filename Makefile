.PHONY: test test-full lint licence oracle veto unsafe-feature bench bench-goal \
	bench-sets bench-calibrate bench-guard bench-model bench-guard-guided \
	tablebases data fmt clippy doc

ORACLE ?= /tmp/470M1-oracle
PROVARI := $(ORACLE)/provari/target/release/provari
TABLEBASES := $(ORACLE)/tablebases/3-4-5
M1 := docs/plans/foundation/measurements/plan1
G1 := docs/plans/guided/measurements/plan1
SPLIT ?= strong
# The per-host thread count chosen by calibration; part of every goal row.
N ?= 1

test: lint licence
	cargo test --workspace
	python3 -m unittest discover -s bench -p 'test_*.py'

test-full: test
	cargo test --workspace -- --ignored
	$(MAKE) unsafe-feature
	$(MAKE) veto

licence:
	scripts/licence.sh

lint:
	cargo fmt --all --check
	cargo clippy --workspace --all-targets -- -D warnings

fmt:
	cargo fmt --all

clippy:
	cargo clippy --workspace --all-targets -- -D warnings

doc:
	cargo doc --workspace --no-deps

unsafe-feature:
	scripts/unsafe_feature_gate.sh

oracle:
	scripts/build_oracle.sh

tablebases:
	scripts/fetch_tablebases.sh

# The learned guide's local inputs; never committed (data/ is ignored).
data:
	data/fetch.sh

veto:
	@test -x $(PROVARI) || \
		{ echo "missing oracle: run make oracle" >&2; exit 1; }
	scripts/veto.sh

# Selection precedes any candidate run; it writes bench/sets/*.json.
bench-sets:
	python3 bench/run_bench.py --mode select --column matched-v1 \
		--set-out bench/sets/matched-v1.json --guide model --threads 1 \
		--out $(M1)/select-matched
	python3 bench/run_bench.py --mode select --column goal-v1 \
		--set-out bench/sets/goal-v1.json --guide model --threads $(N) \
		--tablebases $(TABLEBASES) --out $(M1)/select-goal

bench-calibrate:
	python3 bench/run_bench.py --mode calibrate --guide model \
		--tablebases $(TABLEBASES) --out $(M1)/calibration

# The matched column: reference model guide, one thread, no tablebases.
bench:
	cargo build --release
	python3 bench/run_bench.py --mode row --set bench/sets/matched-v1.json \
		--guide model --threads 1 --claim --out $(M1)/matched

# The goal column: reference plus N threads and the 3-4-5 tablebases.
bench-goal:
	cargo build --release
	python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
		--guide model --threads $(N) --tablebases $(TABLEBASES) --claim \
		--out $(M1)/goal

# The hand guard column: three historical cells, both sides hand, one thread.
bench-guard:
	cargo build --release
	python3 bench/run_bench.py --mode row --set bench/sets/guard.json \
		--guide hand --threads 1 --claim --out $(M1)/guard

# The guided initiative's guard row, in its own measurement directory.
bench-guard-guided:
	cargo build --release
	python3 bench/run_bench.py --mode row --set bench/sets/guard.json \
		--guide hand --threads 1 --claim --out $(G1)/guard

# The matched column with the learned guide on both sides. SPLIT=held-out
# runs the fixed held-out cells; SPLIT=strong (the default) books the row.
bench-model:
	cargo build --release
	python3 bench/run_bench.py --mode row --set bench/sets/matched-v1.json \
		--split $(SPLIT) --guide model --threads 1 --candidate-guide model \
		--candidate-model data/model.json --candidate-network data/network.nnue \
		--claim --out $(G1)/matched-model-$(SPLIT)
