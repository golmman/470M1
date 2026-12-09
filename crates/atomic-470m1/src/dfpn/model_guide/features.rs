//! The provability model's 15 features, from the position, its children's
//! starting numbers and the network's evaluation, and the seed's perturbation
//! of a step. Split from `model_guide.rs` to keep both files under the
//! budget; a child module reaches the guide's fields.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/dfpn/atomic.rs` (feature
//! extraction); see `PROVENANCE.md`.

use crate::board::{Color, Position};
use crate::eval;
use crate::guide::FEATURES;
use crate::moves::Mover;
use crate::types::{BitboardExt, attacks};

use crate::dfpn::Child;
use crate::dfpn::numbers::{DECISIVE, FITTED_QUIET, QUIET, perturb_model_step};

use super::ModelGuide;

impl ModelGuide {
    /// A position's features for the provability model, from the attacker's
    /// side, given its children's starting numbers before any scaling and
    /// the network's evaluation for the side to move.
    pub(super) fn features(
        &self,
        pos: &Position,
        mover: &Mover,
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
            f32::from(mover.in_check()),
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
    pub(super) fn perturb(&self, pos: &Position, step: f32) -> f32 {
        if self.seed == 0 {
            return step;
        }
        let mixed = (pos.hash() ^ self.seed).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let unit = (mixed >> 40) as f32 / (1 << 23) as f32 - 1.0;
        perturb_model_step(step, unit)
    }
}
