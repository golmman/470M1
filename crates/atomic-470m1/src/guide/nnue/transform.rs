//! The pruned network's first layer as the dense stacks read it: products of
//! pairs of clipped values, the side to move's half first.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`transform_for`, `products`; the AVX2 kernel is in `avx2/`); see
//! `PROVENANCE.md`.

use crate::board::Color;

use super::Accumulator;
use super::shared::{HALF, INPUTS, Transformed};
use super::stacks::Network;

impl Network {
    /// The first layer as the dense layers read it, into `out`, with `us`
    /// to move: for the side to move, then the other side, the products of
    /// the first HALF / 2 values and the last, each clipped to 0-255, over
    /// 512, at the first HALF / 2 places of the side's 512, the rest zero;
    /// and which chunks of four outputs are not all zero.
    pub fn transform_for(&self, accumulator: &Accumulator, us: Color, out: &mut Transformed) {
        for (half, side) in [us as usize, us.flip() as usize].into_iter().enumerate() {
            let place = &mut out.values[half * (INPUTS / 2)..(half + 1) * (INPUTS / 2)];
            let (output, rest) = place.split_at_mut(HALF / 2);
            products(
                &accumulator.piece_squares[side],
                &accumulator.threats[side],
                output.try_into().expect("invariant: a side's outputs"),
            );
            rest.fill(0);
        }
        out.list();
    }

    /// The first layer as the dense layers read it, with the side to move.
    pub fn transform(
        &self,
        accumulator: &Accumulator,
        pos: &crate::board::Position,
        out: &mut Transformed,
    ) {
        self.transform_for(accumulator, pos.turn(), out);
    }
}

/// A side's outputs: the two parts of its first layer added, and each of
/// the first HALF / 2 sums times the one HALF / 2 on, both clipped to 0-255,
/// over 512.
pub(super) fn products(
    piece_squares: &[i16; HALF],
    threats: &[i16; HALF],
    output: &mut [u8; HALF / 2],
) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor has AVX2.
        unsafe { super::avx2::products(piece_squares, threats, output) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon") {
        // SAFETY: the processor has NEON.
        unsafe { super::neon::products(piece_squares, threats, output) };
        return;
    }
    products_portable(piece_squares, threats, output);
}

/// `products` one output at a time.
pub(super) fn products_portable(
    piece_squares: &[i16; HALF],
    threats: &[i16; HALF],
    output: &mut [u8; HALF / 2],
) {
    let value = |index: usize| {
        piece_squares[index]
            .wrapping_add(threats[index])
            .clamp(0, 255) as u32
    };
    for (index, output) in output.iter_mut().enumerate() {
        *output = (value(index) * value(index + HALF / 2) / 512) as u8;
    }
}
