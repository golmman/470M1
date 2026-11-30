//! The `Guide` seam: an optional evaluation that scales a position's new
//! children's starting numbers, so that lines that look winnable start cheaper
//! to prove and harder to refute (EF-PN).
//!
//! `Hand` is the hand-crafted evaluation; `NoGuide` is the control that asks for
//! nothing, and must stay a pure `None`, so that `--guide none` is the same tree
//! with every `step` absent. `Model` is provari's learned guide: a provability
//! model reading the expansion and the pruned network's first layer. Every
//! implementation is another value of this trait, not a new branch inside the
//! search.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/dfpn/atomic.rs` (the
//! model branch and feature extraction) and `v0.1.0` (`src/dfpn.rs`, the hand
//! guide); see `PROVENANCE.md`.

use crate::board::{Color, Position};
use crate::eval;
use crate::guide::{Accumulator, FEATURES, Model, Network, RefreshCache, Transformed};
use crate::moves::Mover;
use crate::types::{BitboardExt, attacks};

use super::Child;
use super::numbers::{DECISIVE, FITTED_QUIET, QUIET, perturb_model_step};

/// The evaluation that decides a position for the hand guide.
const HAND_DECISIVE: i32 = 500;

/// What guides the search's starting numbers.
pub trait Guide {
    /// The expanded position's evaluation for the attacker, squashed to a
    /// step from 0, the defender clearly ahead, to 2, the attacker clearly
    /// ahead, when an evaluation guides the search; `None` when none does.
    /// It must not depend on whose turn it is beyond the position itself.
    ///
    /// `children`, `plain` and `depth` are the expansion's context: the
    /// learned guide reads the first two and keeps one first layer per depth.
    fn step(
        &mut self,
        pos: &Position,
        mover: &Mover,
        attacker: Color,
        children: &[Child],
        plain: u32,
        depth: u32,
    ) -> Option<f32>;

    /// A seed to perturb deterministic tie-breaks, or a model's step. The
    /// hand guide and the control have none.
    fn set_seed(&mut self, _seed: u64) {}
}

/// The hand-crafted evaluation, cheap.
#[derive(Clone, Copy, Default)]
pub struct Hand;

impl Guide for Hand {
    fn step(
        &mut self,
        pos: &Position,
        mover: &Mover,
        attacker: Color,
        _children: &[Child],
        _plain: u32,
        _depth: u32,
    ) -> Option<f32> {
        let value = eval::evaluate(pos, mover);
        // An evaluation for the side to move, squashed for the attacker to 0
        // when the defender is clearly ahead, 1 when neither is, or 2.
        let value = if pos.turn() == attacker {
            value
        } else {
            -value
        };
        Some(if value >= HAND_DECISIVE {
            2.0
        } else if value <= -HAND_DECISIVE {
            0.0
        } else {
            1.0
        })
    }
}

/// No guide: every child starts at its move's numbers, unscaled.
#[derive(Clone, Copy, Default)]
pub struct NoGuide;

impl Guide for NoGuide {
    fn step(
        &mut self,
        _pos: &Position,
        _mover: &Mover,
        _attacker: Color,
        _children: &[Child],
        _plain: u32,
        _depth: u32,
    ) -> Option<f32> {
        None
    }
}

/// The learned guide: provari's provability model and the pruned SFNNv20
/// network it reads. It owns the network, one first layer per search depth
/// and the refresh cache, so that the search passes only the expansion.
pub struct ModelGuide {
    model: Model,
    network: Network,
    frames: Vec<Accumulator>,
    transformed: Box<Transformed>,
    refresh_cache: Option<RefreshCache>,
    /// The tie-break seed, already spread over all bits; 0 for none.
    seed: u64,
}

impl ModelGuide {
    /// The learned guide with its model and a loaded network.
    pub fn new(model: Model, network: Network) -> ModelGuide {
        ModelGuide {
            model,
            network,
            frames: Vec::new(),
            transformed: Box::new(Transformed::default()),
            refresh_cache: None,
            seed: 0,
        }
    }

    /// The network's evaluation for the side to move, with its first layer
    /// transformed into `transformed`, where the model reads it. The line's
    /// first layers follow the search down: this depth's from its parent's,
    /// which the parent computed when it expanded.
    fn network_value(&mut self, pos: &Position, depth: u32) -> i32 {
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
        self.network.transform(frame, pos, &mut self.transformed);
        self.network
            .output_for(&self.transformed, frame, pos.turn())
    }

    /// A position's features for the provability model, from the attacker's
    /// side, given its children's starting numbers before any scaling and
    /// the network's evaluation for the side to move.
    fn features(
        &self,
        pos: &Position,
        attacker: Color,
        children: &[Child],
        plain: u32,
        value: i32,
    ) -> [f32; FEATURES] {
        let attacking = pos.turn() == attacker;
        let for_attacker = |value: i32| if attacking { value } else { -value };
        let clip = |value: f32| value.clamp(-3.0, 3.0);
        let net = Some(for_attacker(value));
        let material = eval::material(pos, attacker) - eval::material(pos, attacker.flip());
        let kings_touch = match (pos.king(attacker), pos.king(attacker.flip())) {
            (Some(ours), Some(theirs)) => attacks::king_attacks(ours).contains(theirs),
            _ => false,
        };
        // One pass over the children: those open, the moves, and among the
        // fresh moves the forcing, the strong, the cheapest and the good.
        let (mut open, mut moves, mut losing) = (0, plain as usize, 0);
        let (mut forcing, mut strong, mut good, mut cheapest) = (0, 0, 0, None::<u32>);
        for child in children.iter() {
            let numbers = child.value.numbers;
            open += usize::from(numbers.proof != 0 && numbers.disproof != 0);
            losing += usize::from(child.winning);
            if child.group {
                continue;
            }
            moves += 1;
            if child.fresh {
                forcing += usize::from(numbers.proof <= 8);
                strong += usize::from(numbers.proof == 1);
                good += usize::from(numbers.disproof == 1);
                cheapest = Some(cheapest.map_or(numbers.proof, |known| known.min(numbers.proof)));
            }
        }
        let (forcing, strong, cheapest, good, losing) = if attacking {
            (forcing, strong, cheapest.unwrap_or(QUIET), 0, 0.0)
        } else {
            (
                0,
                0,
                QUIET,
                good,
                losing as f32 / children.len().max(1) as f32,
            )
        };
        let ln = |count: usize| (1.0 + count as f32).ln();
        [
            net.map_or(0.0, |net| clip(net as f32 / 2080.0)),
            net.map_or(0.0, |net| f32::from(net >= DECISIVE)),
            net.map_or(0.0, |net| f32::from(net <= -DECISIVE)),
            clip(material as f32 / 3000.0),
            pos.occupied().count() as f32 / 32.0,
            f32::from(kings_touch),
            f32::from(pos.in_check()),
            ln(moves) / 4.0,
            ln(forcing) / 3.0,
            strong.min(4) as f32 / 4.0,
            if cheapest >= QUIET {
                1.0
            } else {
                cheapest as f32 / FITTED_QUIET
            },
            if attacking { 0.0 } else { ln(open) / 3.0 },
            ln(good) / 3.0,
            losing,
            pos.halfmoves() as f32 / 100.0,
        ]
    }

    /// A model's step moved through its odds by up to 1% either way when a
    /// seed is set, by a hash of the position and the seed, so that every
    /// expansion of a position agrees.
    fn perturb(&self, pos: &Position, step: f32) -> f32 {
        if self.seed == 0 {
            return step;
        }
        let mixed = (pos.hash() ^ self.seed).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let unit = (mixed >> 40) as f32 / (1 << 23) as f32 - 1.0;
        perturb_model_step(step, unit)
    }
}

impl Guide for ModelGuide {
    fn step(
        &mut self,
        pos: &Position,
        _mover: &Mover,
        attacker: Color,
        children: &[Child],
        plain: u32,
        depth: u32,
    ) -> Option<f32> {
        let attacking = pos.turn() == attacker;
        let value = self.network_value(pos, depth);
        let features = self.features(pos, attacker, children, plain, value);
        // The position's first layer, which `network_value` just transformed.
        let layer = self.model.reads_layer().then_some(&*self.transformed);
        let logit = |chance: f32| {
            let chance = chance.clamp(1e-6, 1.0 - 1e-6);
            (chance / (1.0 - chance)).ln()
        };
        // Centred on the share proven among the model's own positions, so
        // that an average position takes the middle step.
        let chance = self.model.predict(attacking, &features, layer);
        let centred = logit(chance) - logit(self.model.prior(attacking));
        Some(self.perturb(pos, 2.0 / (1.0 + (-centred).exp())))
    }

    fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
    }
}

#[cfg(test)]
mod tests {
    use super::{Guide, Hand, ModelGuide, NoGuide};
    use crate::board::Color;
    use crate::guide::{FEATURES, Model, NAMES, Network};
    use crate::moves::Mover;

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

    #[test]
    fn no_guide_is_none_everywhere() {
        for fen in [
            "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
            BALANCED,
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1",
        ] {
            for attacker in [Color::White, Color::Black] {
                assert_eq!(step_for(&mut NoGuide, fen, attacker), None, "{fen}");
            }
        }
    }

    #[test]
    fn hand_steps_are_the_three_bands() {
        for fen in [
            "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
            BALANCED,
            WIN,
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1",
        ] {
            let value =
                step_for(&mut Hand, fen, Color::White).expect("the hand guide always steps");
            assert!([0.0, 1.0, 2.0].contains(&value), "{fen}: {value}");
        }
    }

    #[test]
    fn a_clear_win_reads_two_and_its_mirror_zero() {
        assert_eq!(step_for(&mut Hand, WIN, Color::White), Some(2.0));
        assert_eq!(step_for(&mut Hand, WIN_MIRROR, Color::White), Some(0.0));
    }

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
    fn a_balanced_position_reads_one_whoever_moves() {
        assert_eq!(step_for(&mut Hand, BALANCED, Color::White), Some(1.0));
        assert_eq!(
            step_for(&mut Hand, "4k3/8/8/8/8/8/8/4K3 b - - 0 1", Color::Black),
            Some(1.0)
        );
    }
}
