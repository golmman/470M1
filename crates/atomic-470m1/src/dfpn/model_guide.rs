//! Provari's learned guide: its provability model, the pruned SFNNv20 network
//! it reads, and the network's optional grading of the delayed plain moves.
//!
//! The guide owns the network, one first layer per search depth, the refresh
//! cache and the scratch layers its grade step needs, so that the search
//! passes only the expansion. The plain moves are graded only when the model
//! says so or `--grade` turns it on; the published model leaves them
//! ungraded. An optional memo keeps the network's value and the model arm's
//! first-layer dot by position, so a position expanded again skips the
//! transform and the dense stacks.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/dfpn/atomic.rs` (the
//! model branch, feature extraction and `grade`); see `PROVENANCE.md`.

use crate::board::{Color, Position};
use crate::guide::state::{Reader, Writer};
use crate::guide::{Accumulator, Error, Model, Network, RefreshCache, Transformed};
use crate::moves::Mover;

use std::sync::Arc;
use std::time::Duration;

use super::Child;
use super::Guide;
use super::memo::{Memo, MemoStats};

/// When the plain moves' group opens, the network evaluates the position
/// after each, and all but the best `GRADED` start at `UNGRADED` times their
/// number.
mod grade;

/// The provability model's features and the step's perturbation.
mod features;

/// How long a search runs before the learned guide copies its two weight
/// tables out of the binary's bytes: a short run reads them in place and
/// never pays, a long one pays about this much of the small-page cost, then
/// copies once onto the allocator's huge pages.
pub const COPY_TABLES_AFTER: Duration = Duration::from_millis(100);

/// The learned guide: provari's provability model and the pruned SFNNv20
/// network it reads, with one first layer per search depth and the refresh
/// cache.
pub struct ModelGuide {
    /// Shared between the threads' guides (Stage B): read-only after `new`.
    model: Arc<Model>,
    network: Arc<Network>,
    frames: Vec<Accumulator>,
    transformed: Box<Transformed>,
    refresh_cache: Option<RefreshCache>,
    /// The expanded position's first layer, after a quiet move, for grading.
    scratch_frame: Accumulator,
    scratch_transformed: Box<Transformed>,
    /// Whether the network grades the delayed plain moves.
    grade: bool,
    /// The tie-break seed, already spread over all bits; 0 for none.
    seed: u64,
    /// The position-pure value and dot, when a memo was asked for.
    memo: Option<Memo>,
    /// The elapsed time after which `wall_tick` copies the network's tables.
    copy_after: Duration,
    /// Whether that copy was already asked for.
    copied: bool,
}

impl ModelGuide {
    /// The learned guide with its model and a loaded network. The model's
    /// file decides whether it grades the plain moves.
    pub fn new(model: Model, network: Network) -> ModelGuide {
        let grade = model.grades();
        ModelGuide {
            model: Arc::new(model),
            network: Arc::new(network),
            frames: Vec::new(),
            transformed: Box::new(Transformed::default()),
            refresh_cache: None,
            scratch_frame: Accumulator::default(),
            scratch_transformed: Box::new(Transformed::default()),
            grade,
            seed: 0,
            memo: None,
            copy_after: COPY_TABLES_AFTER,
            copied: false,
        }
    }

    /// The copy's delay, for tests.
    #[cfg(test)]
    fn with_copy_after(mut self, after: Duration) -> ModelGuide {
        self.copy_after = after;
        self
    }

    /// Turns the model's plain-move grading on; it stays on if the file had
    /// it, and an ungraded file stays ungraded without this.
    pub fn with_grade(mut self, grade: bool) -> ModelGuide {
        self.grade |= grade;
        self
    }

    /// Keeps the network's value and the model arm's first-layer dot by
    /// position, in at most `megabytes`; zero leaves the guide unmemoised.
    /// A refused allocation also leaves it unmemoised: the tree is the same.
    pub fn with_memo(self, megabytes: usize) -> ModelGuide {
        self.with_memo_bytes(megabytes << 20)
    }

    /// `with_memo` in bytes, so a helper may ask for exactly its share.
    pub fn with_memo_bytes(mut self, bytes: usize) -> ModelGuide {
        self.memo = Memo::new(bytes);
        self
    }

    /// The network's evaluation for the side to move and the model arm's
    /// first-layer dot. The line's first layers follow the search down: this
    /// depth's from its parent's, which the parent computed when it expanded.
    /// The accumulator is therefore always followed; only the transform and
    /// the dense stacks are read from the memo.
    fn network_value(&mut self, pos: &Position, depth: u32, attacking: bool) -> (i32, f32) {
        let level = depth as usize;
        if self.frames.len() <= level {
            self.frames.resize_with(level + 1, Accumulator::default);
        }
        let (parents, frames) = self.frames.split_at_mut(level);
        let frame = &mut frames[0];
        match parents.last() {
            Some(parent) => {
                let network = &self.network;
                let cache = self
                    .refresh_cache
                    .get_or_insert_with(|| RefreshCache::new(network));
                network
                    .update(parent, pos, frame, cache)
                    .expect("invariant: a loaded network's accumulator");
            }
            None => self
                .network
                .refresh(pos, frame)
                .expect("invariant: a loaded network's accumulator"),
        }
        let hash = pos.hash();
        if let Some(memo) = &mut self.memo
            && let Some((value, dot)) = memo.get(hash)
        {
            return (value, dot);
        }
        self.network.transform(frame, pos, &mut self.transformed);
        let value = self
            .network
            .output_for(&self.transformed, frame, pos.turn());
        let dot = if self.model.reads_layer() {
            self.model.layer_dot(attacking, &self.transformed)
        } else {
            0.0
        };
        if let Some(memo) = &mut self.memo {
            memo.insert(hash, value, dot);
        }
        (value, dot)
    }
}

impl Guide for ModelGuide {
    fn helper(&self) -> Self {
        ModelGuide {
            model: Arc::clone(&self.model),
            network: Arc::clone(&self.network),
            frames: Vec::new(),
            transformed: Box::new(Transformed::default()),
            refresh_cache: None,
            scratch_frame: Accumulator::default(),
            scratch_transformed: Box::new(Transformed::default()),
            grade: self.grade,
            seed: self.seed,
            memo: self.memo.as_ref().and_then(|memo| Memo::new(memo.bytes())),
            copy_after: self.copy_after,
            copied: false,
        }
    }

    fn step(
        &mut self,
        pos: &Position,
        mover: &Mover,
        attacker: Color,
        children: &[Child],
        plain: u32,
        depth: u32,
    ) -> Option<f32> {
        let attacking = pos.turn() == attacker;
        let (value, dot) = self.network_value(pos, depth, attacking);
        let features = self.features(pos, mover, attacker, children, plain, value);
        let layer_dot = self.model.reads_layer().then_some(dot);
        let logit = |chance: f32| {
            let chance = chance.clamp(1e-6, 1.0 - 1e-6);
            (chance / (1.0 - chance)).ln()
        };
        // Centred on the share proven among the model's own positions, so
        // that an average position takes the middle step.
        let chance = self.model.predict(attacking, &features, layer_dot);
        let centred = logit(chance) - logit(self.model.prior(attacking));
        Some(self.perturb(pos, 2.0 / (1.0 + (-centred).exp())))
    }

    fn grade(&mut self, pos: &Position, plain: &mut [Child], depth: u32) {
        self.grade_plain(pos, plain, depth);
    }

    fn grades(&self) -> bool {
        self.grade
    }

    fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
    }

    fn wall_tick(&mut self, elapsed: Duration) {
        if !self.copied && elapsed >= self.copy_after {
            self.copied = true;
            self.network.copy_tables();
        }
    }

    fn memo(&self) -> Option<MemoStats> {
        self.memo.as_ref().map(Memo::stats)
    }

    fn save_state(&self) -> Vec<u8> {
        let mut out = Writer::new();
        out.u64(self.frames.len() as u64);
        for frame in &self.frames {
            frame.save_state(&mut out);
        }
        match &self.refresh_cache {
            Some(cache) => {
                out.bool(true);
                cache.save_state(&mut out);
            }
            None => out.bool(false),
        }
        match &self.memo {
            Some(memo) => {
                out.bool(true);
                memo.save_state(&mut out);
            }
            None => out.bool(false),
        }
        out.bool(self.copied);
        out.bytes
    }

    fn load_state(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let mut input = Reader::new(bytes);
        let frames = input.u64()?;
        if frames > 1_000_000 {
            return Err(Error::State(format!("frame count {frames} is invalid")));
        }
        let mut loaded_frames = Vec::with_capacity(frames as usize);
        for _ in 0..frames {
            loaded_frames.push(Accumulator::load_state(&mut input)?);
        }
        let refresh_cache = if input.bool()? {
            Some(RefreshCache::load_state(&mut input)?)
        } else {
            None
        };
        let memo = if input.bool()? {
            Some(Memo::load_state(&mut input)?)
        } else {
            None
        };
        let copied = input.bool()?;
        if !input.done() {
            return Err(Error::State("trailing bytes after the guide state".into()));
        }
        self.frames = loaded_frames;
        self.refresh_cache = refresh_cache;
        self.memo = memo;
        self.copied = copied;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Guide, ModelGuide};
    use crate::board::Color;
    use crate::clock::Instant;
    use crate::dfpn::Dfpn;
    use crate::guide::{FEATURES, Model, NAMES, Network};
    use crate::moves::Mover;
    use crate::progress::Noop;

    fn step_for<G: Guide>(guide: &mut G, fen: &str, attacker: Color) -> Option<f32> {
        let pos = crate::position(fen).unwrap();
        let mover = Mover::new(&pos);
        guide.step(&pos, &mover, attacker, &[], 0, 0)
    }

    const WIN: &str = "6rk/8/8/8/8/8/8/6QK w - - 0 1";
    /// `WIN` mirrored across the board's horizontal axis: every piece swaps
    /// colour and rank and the side to move flips, so White is as lost as it
    /// was winning.
    const WIN_MIRROR: &str = "6qk/8/8/8/8/8/8/6RK b - - 0 1";
    const BALANCED: &str = "4k3/8/8/8/8/8/8/4K3 w - - 0 1";

    /// A model with no weights keeps the prior's middle step.
    fn centred_model() -> Model {
        let weights = std::iter::repeat_n("0.0", FEATURES)
            .collect::<Vec<_>>()
            .join(",");
        let side = format!("{{\"bias\": 0.0, \"weights\": [{weights}], \"prior\": 0.5}}");
        Model::from_text(&format!(
            "{{\"features\": {NAMES:?}, \"attacker\": {side}, \"defender\": {side}, \"grade\": false}}"
        ))
        .expect("a centred model")
    }

    fn network() -> Option<Network> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/network.nnue");
        path.is_file()
            .then(|| Network::load(&path).expect("the data network"))
    }

    #[test]
    fn a_model_steps_between_zero_and_two_and_is_prior_centred() {
        let Some(first_network) = network() else {
            return;
        };
        let mut guide = ModelGuide::new(centred_model(), first_network);
        for (fen, attacker) in [
            (WIN, Color::White),
            (WIN_MIRROR, Color::White),
            (BALANCED, Color::White),
            ("4k3/8/8/8/8/8/8/4K3 b - - 0 1", Color::Black),
        ] {
            let value = step_for(&mut guide, fen, attacker).expect("the model always steps");
            assert_eq!(value, 1.0, "{fen}: a prior-centred average step");
        }
        let text = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/model.json"),
        )
        .expect("the data model");
        let model = Model::from_text(&text).expect("the data model");
        let Some(network) = network() else { return };
        let mut guide = ModelGuide::new(model, network);
        for (fen, attacker) in [
            (WIN, Color::White),
            (WIN_MIRROR, Color::White),
            (BALANCED, Color::White),
            (BALANCED, Color::Black),
            (
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1",
                Color::White,
            ),
        ] {
            let value = step_for(&mut guide, fen, attacker).expect("the model always steps");
            assert!((0.0..=2.0).contains(&value), "{fen}: {value}");
        }
    }

    #[test]
    fn grading_is_off_by_default_and_with_grade_turns_it_on() {
        let Some(first_network) = network() else {
            return;
        };
        let ungraded = ModelGuide::new(centred_model(), first_network);
        assert!(!ungraded.grades());
        let network = network().expect("the data network");
        let graded = ModelGuide::new(centred_model(), network).with_grade(true);
        assert!(graded.grades());
    }

    /// A memo hit is the fresh value and the fresh dot to the bit, for a
    /// position with the search's attacker on either side: castling, a legal
    /// en passant square, an explosion-adjacent position and the core.
    #[test]
    fn a_memo_hit_is_the_fresh_value_and_dot() {
        let Some(_) = network() else { return };
        let text = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/model.json"),
        )
        .expect("the data model");
        let positions = [
            ("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", Color::White),
            ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", Color::White),
            ("6rk/8/8/8/8/8/8/6QK w - - 0 1", Color::White),
            ("6qk/8/8/8/8/8/8/6RK b - - 0 1", Color::Black),
            (
                "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
                Color::White,
            ),
            (
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1",
                Color::Black,
            ),
        ];
        for (fen, attacker) in positions {
            let pos = crate::position(fen).unwrap();
            let attacking = pos.turn() == attacker;
            let network = network().expect("the data network");
            let model = Model::from_text(&text).expect("the data model");
            let mut guide = ModelGuide::new(model, network).with_memo(1);
            let (value, dot) = guide.network_value(&pos, 0, attacking);
            let (hit_value, hit_dot) = guide.network_value(&pos, 0, attacking);
            assert_eq!(value, hit_value, "{fen}: value moved on a hit");
            assert_eq!(
                dot.to_bits(),
                hit_dot.to_bits(),
                "{fen}: dot moved on a hit"
            );
            assert_eq!(
                hit_value,
                guide.network.evaluate(&pos).expect("a fresh value"),
                "{fen}: a hit differs from Network::evaluate"
            );
            let mut accumulator = crate::guide::Accumulator::default();
            guide
                .network
                .refresh(&pos, &mut accumulator)
                .expect("refresh");
            let mut transformed = crate::guide::Transformed::default();
            guide
                .network
                .transform(&accumulator, &pos, &mut transformed);
            assert_eq!(
                hit_dot.to_bits(),
                guide.model.layer_dot(attacking, &transformed).to_bits(),
                "{fen}: a hit differs from a fresh dot"
            );
            assert_eq!(Guide::memo(&guide).expect("a memo").hits, 1, "{fen}");
        }
    }

    /// The data network's file, read once and leaked to `'static`, for
    /// `from_static` to borrow its tables from.
    fn static_bytes() -> Option<&'static [u8]> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/network.nnue");
        std::fs::read(path)
            .ok()
            .map(|bytes| &*Box::leak(bytes.into_boxed_slice()))
    }

    /// The published model, from `data/model.json`.
    fn data_model() -> Model {
        let text = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/model.json"),
        )
        .expect("the data model");
        Model::from_text(&text).expect("the data model")
    }

    const CORE: &str = "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1";

    /// Copying the tables at a wall tick changes none of the one-thread
    /// counters: the copy holds the same bytes, so the tree is the same.
    #[test]
    fn the_table_copy_keeps_the_counters() {
        let Some(bytes) = static_bytes() else { return };
        let run = |after: Duration| {
            let guide = ModelGuide::new(
                data_model(),
                Network::from_static(bytes).expect("the data network"),
            )
            .with_copy_after(after);
            let root = crate::position(CORE).unwrap();
            let mut search = Dfpn::try_new(
                &root,
                guide,
                Instant::now() + Duration::from_secs(10),
                (16, 16),
                Noop,
            )
            .expect("the test's memory");
            search.set_eval_limit(200_000);
            let moves = search.solve(&root);
            let counters = (
                moves,
                search.nodes,
                search.evals,
                search.expansions,
                search.root_numbers,
            );
            (counters, search.guide.network.tables_copied())
        };
        let (copied, copied_flag) = run(Duration::ZERO);
        let (in_place, in_place_flag) = run(Duration::MAX);
        assert_eq!(copied, in_place, "the copy changed the counters");
        assert!(copied_flag, "ZERO's search never copied the tables");
        assert!(!in_place_flag, "MAX's search copied the tables");
        assert!(copied.1 > 1024, "no wall tick had run yet");
    }

    /// Two threads still prove a checked win while one copies the tables at
    /// its wall tick.
    #[test]
    fn threads_prove_a_win_while_the_tables_copy() {
        let Some(bytes) = static_bytes() else { return };
        let root = crate::position(CORE).unwrap();
        let guide = ModelGuide::new(
            data_model(),
            Network::from_static(bytes).expect("the data network"),
        )
        .with_copy_after(Duration::ZERO);
        let mut search = Dfpn::try_with_threads(
            &root,
            guide,
            Instant::now() + Duration::from_secs(10),
            (16, 16),
            Noop,
            2,
        )
        .expect("the test's memory");
        let moves = search.solve(&root);
        assert!(moves.is_some(), "two threads found no win");
        let (_, bytes) = crate::format::encode(&root, root.turn(), |pos| {
            let key = (pos.hash(), pos.halfmoves());
            search.winning_move(pos, &key)
        })
        .unwrap();
        let checked = atomic_470m1_check::check_proof("threaded", &bytes);
        assert_eq!(checked["valid"], true, "{checked}");
        assert!(search.guide.network.tables_copied());
    }
}
