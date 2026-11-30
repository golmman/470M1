//! The network's grade of a just-opened plain-move group: the best few keep
//! their numbers, the rest start dearer. Split from `model_guide.rs` to keep
//! both files under the budget; a child module reaches the guide's fields.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/dfpn/atomic.rs`
//! (`GRADED`, `UNGRADED`, `grade`); see `PROVENANCE.md`.

use crate::board::Position;

use super::ModelGuide;
use crate::dfpn::Child;

/// When the plain moves' group opens, the network evaluates the position
/// after each, and all but the best `GRADED` start at `UNGRADED` times their
/// number.
const GRADED: usize = 3;
const UNGRADED: u32 = 3;

impl ModelGuide {
    /// Raises the starting numbers of the plain moves the network likes less
    /// than its best `GRADED`, by its evaluation after each.
    pub(super) fn grade_plain(&mut self, pos: &Position, plain: &mut [Child], depth: u32) {
        let level = depth as usize;
        if !self.grade || plain.len() <= GRADED || self.frames.len() <= level {
            return;
        }
        let parent = &self.frames[level];
        // The best GRADED values and their moves, earlier moves first among
        // equal values.
        let mut best: [Option<(i32, usize)>; GRADED] = [None; GRADED];
        for (index, child) in plain.iter().enumerate() {
            if !child.fresh {
                continue;
            }
            // A plain move is quiet and not a king's: its first layer follows
            // from the expanded position's without building the position.
            let (m, them) = (child.m, pos.turn().flip());
            self.network
                .update_quiet(parent, m.from(), m.to(), &mut self.scratch_frame)
                .expect("invariant: a loaded network's accumulator");
            self.network
                .transform_for(&self.scratch_frame, them, &mut self.scratch_transformed);
            // The defender moves next: the mover's view is the negation.
            let value =
                -self
                    .network
                    .output_for(&self.scratch_transformed, &self.scratch_frame, them);
            debug_assert_eq!(
                value,
                -self
                    .network
                    .evaluate(&pos.play(m))
                    .expect("invariant: a loaded network's accumulator")
            );
            // Moves come in order, so only a higher value displaces a kept
            // one.
            if let Some(place) = best
                .iter()
                .position(|kept| kept.is_none_or(|(kept, _)| value > kept))
            {
                best.copy_within(place..GRADED - 1, place + 1);
                best[place] = Some((value, index));
            }
        }
        for (index, child) in plain.iter_mut().enumerate() {
            if child.fresh && !best.iter().flatten().any(|&(_, kept)| kept == index) {
                let numbers = &mut child.value.numbers;
                numbers.proof = (numbers.proof * UNGRADED).min(1 << 24);
            }
        }
    }
}
