//! The pruned network's dense layer stacks: 1024 → 32 → 32 → 1, chosen among
//! 192 architectures by the pieces.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`Network`, `Stack`, `first_layer`, `later_layers`, `dot`, `clipped`,
//! `squared`; the AVX2 kernels are in `avx2/`); see `PROVENANCE.md`.

use std::sync::atomic::AtomicBool;

use crate::board::Color;

use super::accumulator::Accumulator;
use super::shared::{HALF, Transformed};
use super::weights::Weights;

/// The dense layers' outputs before the last.
pub(super) const FC0: usize = 32;
pub(super) const FC1: usize = 32;
/// The inputs of the last dense layer: both activations of both layers
/// before it.
pub(super) const LAST: usize = 2 * FC0 + 2 * FC1;
/// The layer stacks a position chooses among.
pub(super) const STACKS: usize = 192;
pub(super) const WEIGHT_SCALE_BITS: u32 = 6;

pub struct Network {
    pub(super) biases: Box<[i16; HALF]>,
    /// The threats' rows, then the pawn pairs', HALF weights each.
    pub(super) threats: Weights,
    /// The piece-square rows, block after block.
    pub(super) piece_squares: Weights,
    /// A `copy_tables` call is already copying, or has copied.
    pub(super) copying: AtomicBool,
    pub(super) stacks: Vec<Stack>,
    /// Which of the stored stacks each of the 192 uses.
    pub(super) stored: [u16; STACKS],
    /// The factor, a numerator and a denominator, that brings the values to
    /// run3b's units.
    pub(super) scale: (i64, i64),
}

pub(super) struct Stack {
    pub(super) b0: [i32; FC0],
    /// The first dense layer's weights by chunk of the first layer: for each
    /// four inputs, the four weights of every output in turn.
    pub(super) w0: Vec<i8>,
    pub(super) b1: [i32; FC1],
    /// The second dense layer's weights, a row of 64 an output.
    pub(super) w1: Vec<i8>,
    pub(super) b2: i32,
    pub(super) w2: [i8; LAST],
}

/// The first dense layer, over the first layer's nonzero chunks only: a
/// chunk of zeros adds nothing to any output.
pub(super) fn first_layer(weights: &[i8], transformed: &Transformed, sums: &mut [i32; FC0]) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor has AVX2.
        unsafe { super::avx2::first_layer(weights, transformed, sums) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon")
        && std::arch::is_aarch64_feature_detected!("dotprod")
    {
        // SAFETY: the processor has NEON and dotprod.
        unsafe { super::neon::first_layer(weights, transformed, sums) };
        return;
    }
    first_layer_portable(weights, transformed, sums);
}

/// `first_layer` one nonzero chunk at a time.
pub(super) fn first_layer_portable(
    weights: &[i8],
    transformed: &Transformed,
    sums: &mut [i32; FC0],
) {
    let [even, odd] = transformed.nonzero();
    for &chunk in even.iter().chain(odd) {
        let chunk = usize::from(chunk);
        let inputs = &transformed.values[chunk * 4..chunk * 4 + 4];
        let (rows, _) = weights[chunk * FC0 * 4..(chunk + 1) * FC0 * 4].as_chunks::<4>();
        for (sum, row) in sums.iter_mut().zip(rows) {
            *sum = sum.wrapping_add(dot(row, inputs));
        }
    }
}

/// The layers after the first dense one, from its sums: both its
/// activations, the second dense layer and both of its, and the output's
/// sum over all four, with the first layer's last two sums added and taken
/// away.
pub(super) fn later_layers(stack: &Stack, sums: &[i32; FC0]) -> i32 {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor has AVX2.
        return unsafe { super::avx2::later_layers(stack, sums) };
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon")
        && std::arch::is_aarch64_feature_detected!("dotprod")
    {
        // SAFETY: the processor has NEON and dotprod.
        return unsafe { super::neon::later_layers(stack, sums) };
    }
    later_layers_portable(stack, sums)
}

/// `later_layers` with the plain dot product.
pub(super) fn later_layers_portable(stack: &Stack, sums: &[i32; FC0]) -> i32 {
    let mut inputs = [0u8; LAST];
    let (first, second) = inputs.split_at_mut(2 * FC0);
    for (index, &sum) in sums.iter().enumerate() {
        first[index] = squared(sum, WEIGHT_SCALE_BITS + 1);
        first[FC0 + index] = clipped(sum, WEIGHT_SCALE_BITS + 1);
    }
    for index in 0..FC1 {
        let row = &stack.w1[index * 2 * FC0..(index + 1) * 2 * FC0];
        let sum = stack.b1[index].wrapping_add(dot(row, first));
        second[index] = squared(sum, WEIGHT_SCALE_BITS);
        second[FC1 + index] = clipped(sum, WEIGHT_SCALE_BITS);
    }
    stack
        .b2
        .wrapping_add(dot(&stack.w2, &inputs))
        .wrapping_add(sums[FC0 - 2])
        .wrapping_sub(sums[FC0 - 1])
}

fn dot(weights: &[i8], inputs: &[u8]) -> i32 {
    weights
        .iter()
        .zip(inputs)
        .map(|(&weight, &input)| i32::from(weight) * i32::from(input))
        .fold(0, i32::wrapping_add)
}

/// A sum as the next layer reads it: over `2^bits`, clipped to 0-127.
fn clipped(sum: i32, bits: u32) -> u8 {
    (sum >> bits).clamp(0, 127) as u8
}

/// A sum's square as the next layer reads it: over `2^(2 bits + 7)`, at
/// most 127.
fn squared(sum: i32, bits: u32) -> u8 {
    ((i64::from(sum) * i64::from(sum)) >> (2 * bits + 7)).min(127) as u8
}

impl Network {
    /// `output_for` for a position with `us` to move, whose pieces the
    /// first layer holds.
    pub fn output_for(
        &self,
        transformed: &super::Transformed,
        accumulator: &Accumulator,
        us: Color,
    ) -> i32 {
        let stack = &self.stacks[usize::from(self.stored[accumulator.board.stack(us as usize)])];
        let mut sums = stack.b0;
        first_layer(&stack.w0, transformed, &mut sums);
        let total = later_layers(stack, &sums);
        // The layers count 128 * 64 * 2 to one, where the evaluation counts
        // 600 * 16; then its sixteenths, in run3b's units.
        let value = ((i64::from(total) * (600 * 16) / (128 * 64 * 2)) as i32) / 16;
        let (numerator, denominator) = self.scale;
        (i64::from(value) * numerator / denominator) as i32
    }
}
