//! The `Guide` seam: an optional evaluation that scales a position's new
//! children's starting numbers, so that lines that look winnable start cheaper
//! to prove and harder to refute (EF-PN).
//!
//! `Hand` is the hand-crafted evaluation; `NoGuide` is the control that asks for
//! nothing, and must stay a pure `None`, so that `--guide none` is the same tree
//! with every `step` absent. `ModelGuide` is provari's learned guide, in its
//! own module. Every implementation is another value of this trait, not a new
//! branch inside the search.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/dfpn/atomic.rs` (the
//! model branch and feature extraction) and `v0.1.0` (`src/dfpn.rs`, the hand
//! guide); see `PROVENANCE.md`.

use std::time::Duration;

use crate::board::{Color, Position};
use crate::eval;
use crate::moves::Mover;

use super::Child;
use super::memo::MemoStats;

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

    /// Reorders a just-opened plain-move group by the network: the best few
    /// stay, the rest start dearer. The hand guide and the control leave the
    /// group as it is; a model grades only when its file or `--grade` says so.
    fn grade(&mut self, _pos: &Position, _plain: &mut [Child], _depth: u32) {}

    /// Whether this guide grades the plain-move group; it is reported in
    /// `--json` and only a grading guide's `grade` does anything.
    fn grades(&self) -> bool {
        false
    }

    /// A seed to perturb deterministic tie-breaks, or a model's step. The
    /// hand guide and the control have none.
    fn set_seed(&mut self, _seed: u64) {}

    /// Called at the search's wall tick with the time since it started; the
    /// learned guide copies its tables once a search runs long, the hand
    /// guide and the control do nothing.
    fn wall_tick(&mut self, _elapsed: Duration) {}

    /// The learned guide's memo counters, when it has a memo. The hand guide
    /// and the control allocate none.
    fn memo(&self) -> Option<MemoStats> {
        None
    }

    /// A helper thread's guide: the same read-only data shared, a fresh copy
    /// of everything mutable, including a memo of the same size.
    fn helper(&self) -> Self;

    /// The guide's mutable state, for a checkpoint; empty when it has none.
    fn save_state(&self) -> Vec<u8> {
        Vec::new()
    }

    /// Restores the mutable state saved by `save_state`.
    fn load_state(&mut self, bytes: &[u8]) -> Result<(), crate::guide::Error> {
        if bytes.is_empty() {
            Ok(())
        } else {
            Err(crate::guide::Error::State(
                "this guide has no mutable state to restore".into(),
            ))
        }
    }
}

/// The hand-crafted evaluation, cheap.
#[derive(Clone, Copy, Default)]
pub struct Hand;

impl Guide for Hand {
    fn helper(&self) -> Self {
        *self
    }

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
    fn helper(&self) -> Self {
        *self
    }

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

#[cfg(test)]
mod tests {
    use super::{Guide, Hand, NoGuide};
    use crate::board::Color;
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
            assert!(
                [0.0, 1.0].contains(&value) || value == 2.0,
                "{fen}: {value}"
            );
        }
    }

    #[test]
    fn a_clear_win_reads_two_and_its_mirror_zero() {
        assert_eq!(step_for(&mut Hand, WIN, Color::White), Some(2.0));
        assert_eq!(step_for(&mut Hand, WIN_MIRROR, Color::White), Some(0.0));
    }

    #[test]
    fn a_balanced_position_reads_one_whoever_moves() {
        assert_eq!(step_for(&mut Hand, BALANCED, Color::White), Some(1.0));
        assert_eq!(
            step_for(&mut Hand, "4k3/8/8/8/8/8/8/4K3 b - - 0 1", Color::Black),
            Some(1.0)
        );
    }

    #[test]
    fn only_a_model_grades_and_neither_of_these_does() {
        assert!(!Hand.grades());
        assert!(!NoGuide.grades());
        let pos = crate::position(BALANCED).unwrap();
        let mut children = Vec::new();
        Hand.grade(&pos, &mut children, 0);
        NoGuide.grade(&pos, &mut children, 0);
        assert!(children.is_empty());
    }
}
