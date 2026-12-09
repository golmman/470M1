//! varifish's Atomic networks in Stockfish's design, pruned for provari:
//! `PRV2` only. The file's first layer is 1024 values, the side to move's
//! half first; the dense stacks read 1024 → 32 → 32 → 1.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/mod.rs` (facade)
//! and `src/nnue/sfnnv20.rs`; the legacy format is absent; see
//! `PROVENANCE.md`.

mod accumulator;
#[cfg(target_arch = "x86_64")]
mod avx2;
mod board;
mod format;
mod inputs;
#[cfg(test)]
mod kernel_tests;
#[cfg(target_arch = "aarch64")]
mod neon;
mod rows;
mod shared;
mod stacks;
mod threats;
mod transform;
mod update;
mod weights;

pub use accumulator::{Accumulator, RefreshCache};
pub use shared::Transformed;
pub use stacks::Network;

use crate::board::Position;
use crate::guide::Result;

impl Network {
    /// The evaluation for the side to move, in the engine's internal units
    /// (208 to a pawn in Atomic-Stockfish's networks), computed from scratch.
    pub fn evaluate(&self, pos: &Position) -> Result<i32> {
        let mut accumulator = Accumulator::default();
        self.refresh(pos, &mut accumulator)?;
        let mut transformed = Transformed::default();
        self.transform(&accumulator, pos, &mut transformed);
        Ok(self.output_for(&transformed, &accumulator, pos.turn()))
    }

    /// The first layer for the side to move, computed from scratch.
    pub fn evaluate_layer(&self, pos: &Position) -> Result<[u8; 1024]> {
        let mut accumulator = Accumulator::default();
        self.refresh(pos, &mut accumulator)?;
        let mut transformed = Transformed::default();
        self.transform(&accumulator, pos, &mut transformed);
        Ok(transformed.values)
    }
}
