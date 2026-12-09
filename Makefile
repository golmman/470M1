.PHONY: test test-full lint licence oracle veto unsafe-feature release pgo \
	bench bench-goal bench-sets bench-calibrate bench-guard bench-model \
	bench-guard-guided bench-best-default bench-best-default-held-out \
	bench-goal-default bench-goal-default-held-out bench-guard-default \
	tablebases data fmt clippy doc

ORACLE ?= /tmp/470M1-oracle
PROVARI := $(ORACLE)/provari/target/release/provari
TABLEBASES := $(ORACLE)/tablebases/3-4-5
M1 := docs/plans/foundation/measurements/plan1
G1 := docs/plans/guided/measurements/plan1
G9 := docs/plans/guided/measurements/plan9
SPLIT ?= strong
# The per-host thread count chosen by calibration; part of every goal row.
N ?= 1
# The self-contained product binary: the learned guide's data is embedded.
BUNDLED_BIN ?= target/release/470MI
# Profile for this CPU family, written by `make pgo`; read by `make release`.
PGO_PROFILE ?= pgo/$(shell uname -m).profdata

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

# The product build: the default learned guide needs no data/ at run time.
# Builds with PGO_PROFILE when that file exists, else plain with a notice.
release:
ifneq ($(wildcard $(PGO_PROFILE)),)
	RUSTFLAGS="-Cprofile-use=$(abspath $(PGO_PROFILE))" \
		cargo build --release --features bundled-data
else
	@echo "make release: no $(PGO_PROFILE); building without a profile" >&2
	cargo build --release --features bundled-data
endif

# Re-train PGO_PROFILE from pgo/train.json; needs rustup's llvm-tools.
pgo:
	scripts/pgo_train.sh $(shell uname -m) worktree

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
		--guide model --threads 1 --candidate-threads 1 --claim \
		--out $(M1)/matched

# The goal column: reference plus N threads and the 3-4-5 tablebases.
bench-goal:
	cargo build --release
	python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
		--guide model --threads $(N) --tablebases $(TABLEBASES) \
		--candidate-threads 1 --claim --out $(M1)/goal

# The hand guard column: three historical cells, both sides hand, one thread.
bench-guard:
	cargo build --release
	python3 bench/run_bench.py --mode row --set bench/sets/guard.json \
		--guide hand --threads 1 --candidate-threads 1 --claim \
		--out $(M1)/guard

# The guided initiative's guard row, in its own measurement directory.
bench-guard-guided:
	cargo build --release
	python3 bench/run_bench.py --mode row --set bench/sets/guard.json \
		--guide hand --threads 1 --candidate-threads 1 --claim \
		--out $(G1)/guard

# Product rows: the default model guide, embedded data, no candidate flag.
# The reference is the G12 choice (model, one thread, 3-4-5).
bench-best-default: release
	python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
		--guide model --threads 1 --tablebases $(TABLEBASES) --repeats 5 \
		--bin $(BUNDLED_BIN) --candidate-defaults --candidate-bundled --claim \
		--out $(G9)/best-strong

bench-best-default-held-out: release
	python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
		--split held-out --guide model --threads 1 --tablebases $(TABLEBASES) \
		--repeats 5 --bin $(BUNDLED_BIN) --candidate-defaults --candidate-bundled \
		--claim --out $(G9)/best-held-out

bench-goal-default: release
	python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
		--guide model --threads 1 --tablebases $(TABLEBASES) --repeats 3 \
		--bin $(BUNDLED_BIN) --candidate-defaults --candidate-bundled \
		--candidate-threads 1 --claim --out $(G9)/goal-strong

bench-goal-default-held-out: release
	python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
		--split held-out --guide model --threads 1 --tablebases $(TABLEBASES) \
		--repeats 3 --bin $(BUNDLED_BIN) --candidate-defaults --candidate-bundled \
		--candidate-threads 1 --claim --out $(G9)/goal-held-out

bench-guard-default: release
	python3 bench/run_bench.py --mode row --set bench/sets/guard.json \
		--guide hand --threads 1 --candidate-guide hand --candidate-bundled \
		--candidate-threads 1 --bin $(BUNDLED_BIN) --claim --out $(G9)/guard

# The matched column with the learned guide on both sides. SPLIT=held-out
# runs the fixed held-out cells; SPLIT=strong (the default) books the row.
bench-model:
	cargo build --release
	python3 bench/run_bench.py --mode row --set bench/sets/matched-v1.json \
		--split $(SPLIT) --guide model --threads 1 --candidate-guide model \
		--candidate-model data/model.json --candidate-network data/network.nnue \
		--candidate-threads 1 --claim --out $(G1)/matched-model-$(SPLIT)
