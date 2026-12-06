//! The NEON kernels for the dense stacks: the first layer over the nonzero
//! chunks, the later layers and both kinds of activation, the dot products
//! on the `dotprod` extension.
//!
//! Provenance: adapted from this repository's `avx2/dense.rs` (2026-12-02),
//! itself adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`avx2::{first_layer, later_layers, activations}`); see
//! `PROVENANCE.md`.

use std::arch::aarch64::{
    int32x4_t, vaddq_s32, vaddvq_s32, vcombine_s16, vcombine_u16, vdotq_s32, vdup_n_s8,
    vdupq_n_s32, vget_low_s16, vld1q_dup_u32, vld1q_s8, vld1q_s32, vld1q_u8, vmax_s8, vmovn_u32,
    vmull_high_s16, vmull_s16, vqmovn_s16, vqmovn_s32, vreinterpretq_s8_u8, vreinterpretq_s8_u32,
    vreinterpretq_s16_u16, vreinterpretq_u32_s32, vshlq_s32, vshlq_u32, vst1_s8, vst1q_s32,
};

use super::super::shared::{CHUNKS, Transformed};
use super::super::stacks::{FC0, FC1, LAST, Stack, WEIGHT_SCALE_BITS};

/// `first_layer`: each nonzero chunk's four inputs, repeated, against its
/// 32 outputs' weights, four outputs a register, the even chunks and the odd
/// ones into separate sums, so that they need not wait on each other. Inputs
/// are at most 127, so they are safe as the signed half of a dot product.
///
/// # Safety
///
/// The processor must have NEON and `dotprod`.
#[target_feature(enable = "dotprod")]
pub(in crate::guide::nnue) unsafe fn first_layer(
    weights: &[i8],
    transformed: &Transformed,
    sums: &mut [i32; FC0],
) {
    assert_eq!(
        weights.len(),
        CHUNKS * FC0 * 4,
        "invariant: every chunk has every output's four weights"
    );
    let [even, odd] = transformed.nonzero();
    let both = even.len().min(odd.len());
    let mut first = [vdupq_n_s32(0); FC0 / 4];
    let mut second = [vdupq_n_s32(0); FC0 / 4];
    // SAFETY: `sums` holds FC0 values, four per register.
    unsafe {
        for (four, total) in first.iter_mut().enumerate() {
            *total = vld1q_s32(sums.as_ptr().add(four * 4));
        }
    }
    // Adds a chunk's four inputs times its 32 outputs' weights to `totals`,
    // four outputs each.
    let products = |totals: &mut [int32x4_t; FC0 / 4], chunk: u16| {
        let chunk = usize::from(chunk);
        assert!(
            chunk < CHUNKS,
            "invariant: a listed chunk lies inside values"
        );
        // SAFETY: the chunk is below CHUNKS, so the loads read 4 bytes
        // inside `values` and 128 inside `weights`.
        unsafe {
            let inputs = transformed.values.as_ptr().add(chunk * 4).cast::<u32>();
            let x = vreinterpretq_s8_u32(vld1q_dup_u32(inputs));
            let rows = weights.as_ptr().add(chunk * FC0 * 4);
            for (four, total) in totals.iter_mut().enumerate() {
                *total = vdotq_s32(*total, x, vld1q_s8(rows.add(four * 16)));
            }
        }
    };
    for (&a, &b) in even[..both].iter().zip(&odd[..both]) {
        products(&mut first, a);
        products(&mut second, b);
    }
    for &chunk in even[both..].iter().chain(&odd[both..]) {
        products(&mut first, chunk);
    }
    // SAFETY: `sums` has 32 values, four per register.
    unsafe {
        for (four, (first, second)) in first.into_iter().zip(second).enumerate() {
            vst1q_s32(sums.as_mut_ptr().add(four * 4), vaddq_s32(first, second));
        }
    }
}

/// `later_layers`: the activations of 32 sums at a time, and the dense
/// layers 64 inputs at a time, each row a dot product, four products to a
/// lane and the four lanes added up.
///
/// # Safety
///
/// The processor must have NEON and `dotprod`.
#[target_feature(enable = "dotprod")]
pub(in crate::guide::nnue) unsafe fn later_layers(stack: &Stack, sums: &[i32; FC0]) -> i32 {
    assert!(
        stack.w1.len() == FC1 * 2 * FC0,
        "invariant: every second-layer output has a row"
    );
    let mut inputs = [0u8; LAST];
    let mut second = [0i32; FC1];
    // SAFETY: `sums` and `second` hold 32 values, `inputs` and `w2` 128
    // bytes, of which each layer's activations take 64, and each row of
    // `w1` 64.
    unsafe {
        activations(sums.as_ptr(), WEIGHT_SCALE_BITS + 1, inputs.as_mut_ptr());
        for index in 0..FC1 {
            let row = stack.w1.as_ptr().add(index * 2 * FC0);
            let sum = stack.b1[index].wrapping_add(dot(row, inputs.as_ptr(), 2 * FC0));
            second[index] = sum;
        }
        activations(
            second.as_ptr(),
            WEIGHT_SCALE_BITS,
            inputs.as_mut_ptr().add(2 * FC0),
        );
        let total = dot(stack.w2.as_ptr(), inputs.as_ptr(), LAST);
        stack
            .b2
            .wrapping_add(total)
            .wrapping_add(sums[FC0 - 2])
            .wrapping_sub(sums[FC0 - 1])
    }
}

/// `weights` times `inputs`, both signed bytes of at most 127 in magnitude,
/// four products to a lane, then the lanes added.
///
/// # Safety
///
/// The processor must have NEON and `dotprod`, and `len` bytes be readable
/// at both pointers.
#[target_feature(enable = "dotprod")]
unsafe fn dot(weights: *const i8, inputs: *const u8, len: usize) -> i32 {
    let mut total = vdupq_n_s32(0);
    // SAFETY: the loads read 16 bytes at `at` inside the `len` bytes.
    unsafe {
        for at in (0..len).step_by(16) {
            let inputs = vreinterpretq_s8_u8(vld1q_u8(inputs.add(at)));
            total = vdotq_s32(total, inputs, vld1q_s8(weights.add(at)));
        }
    }
    vaddvq_s32(total)
}

/// Both activations of 32 sums, into 64 bytes: `squared`'s, then
/// `clipped`'s. The sums are first saturated to 16 bits, beyond which a
/// square is over 127 and a clipped sum 127 or 0 anyway; a square's high
/// 16 bits are then shifted down, and saturation to a byte clips.
///
/// # Safety
///
/// The processor must have NEON and `dotprod`, 32 values be readable at
/// `sums` and 64 bytes writable at `output`.
#[target_feature(enable = "dotprod")]
unsafe fn activations(sums: *const i32, bits: u32, output: *mut u8) {
    let by_bits = vdupq_n_s32(-(bits as i32));
    let by_square = vdupq_n_s32(-(2 * bits as i32 + 7));
    // SAFETY: the loads read 32 values at `sums`, and the stores write
    // 64 bytes at `output`.
    unsafe {
        let squared = |words| {
            let low = vmull_s16(vget_low_s16(words), vget_low_s16(words));
            let high = vmull_high_s16(words, words);
            let low = vshlq_u32(vreinterpretq_u32_s32(low), by_square);
            let high = vshlq_u32(vreinterpretq_u32_s32(high), by_square);
            vreinterpretq_s16_u16(vcombine_u16(vmovn_u32(low), vmovn_u32(high)))
        };
        for group in 0..4 {
            let first = vld1q_s32(sums.add(group * 8));
            let second = vld1q_s32(sums.add(group * 8 + 4));
            let words = vcombine_s16(vqmovn_s32(first), vqmovn_s32(second));
            vst1_s8(output.add(group * 8).cast(), vqmovn_s16(squared(words)));
            let clipped = vcombine_s16(
                vqmovn_s32(vshlq_s32(first, by_bits)),
                vqmovn_s32(vshlq_s32(second, by_bits)),
            );
            vst1_s8(
                output.add(32 + group * 8).cast(),
                vmax_s8(vqmovn_s16(clipped), vdup_n_s8(0)),
            );
        }
    }
}
