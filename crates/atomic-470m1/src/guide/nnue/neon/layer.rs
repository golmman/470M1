//! The NEON kernels for the accumulator's rows and the transform: the
//! changed-rows tiles, the outputs' products and the nonzero-chunk list.
//!
//! Provenance: adapted from this repository's `avx2/layer.rs` (2026-12-02),
//! itself adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`change_rows_in_tiles`, `avx2::{widened, change_rows, products}`) and
//! `src/nnue/legacy.rs` (`avx2::list`, `SET_BITS`, `SET_COUNTS`); see
//! `PROVENANCE.md`.

use std::arch::aarch64::{
    int16x8_t, vadd_u16, vaddq_s16, vceqq_u32, vcombine_u16, vdup_n_u16, vdupq_n_s16, vdupq_n_u32,
    vget_lane_u64, vld1_s8, vld1_u16, vld1q_s16, vld1q_u8, vmaxq_s16, vminq_s16, vmovl_s8,
    vmovn_u16, vmovn_u32, vmulq_u16, vmvnq_u32, vreinterpret_u64_u8, vreinterpretq_u16_s16,
    vreinterpretq_u32_u8, vshrq_n_u16, vshrq_n_u32, vst1_u8, vst1_u16, vst1q_s16, vsubq_s16,
};

use super::super::shared::{CHUNKS, HALF, INPUTS};

/// `change_rows` with a processor's vectors: `$registers` registers of
/// `$lanes` values at a time, every row applied to them before they are
/// stored, so that the values are read and written once however many rows
/// change. `$widen` reads `$lanes` weights as values. Every row must lie
/// inside `$weights`.
macro_rules! change_rows_in_tiles {
    (
        $lanes:expr, $registers:expr, $load:ident, $store:ident, $add:ident, $sub:ident,
        $widen:ident, $weights:expr, $from:expr, $to:expr, $removed:expr, $added:expr
    ) => {{
        const LANES: usize = $lanes;
        const REGISTERS: usize = $registers;
        const { assert!(HALF.is_multiple_of(LANES * REGISTERS)) };
        let (weights, from, to) = ($weights.as_ptr(), $from.as_ptr(), $to.as_mut_ptr());
        for tile in (0..HALF).step_by(LANES * REGISTERS) {
            let mut sums = [$load(from.add(tile)); REGISTERS];
            for (register, sum) in sums.iter_mut().enumerate().skip(1) {
                *sum = $load(from.add(tile + register * LANES));
            }
            for &row in $removed {
                let row = weights.add(row as usize * HALF + tile);
                for (register, sum) in sums.iter_mut().enumerate() {
                    *sum = $sub(*sum, $widen(row.add(register * LANES)));
                }
            }
            for &row in $added {
                let row = weights.add(row as usize * HALF + tile);
                for (register, sum) in sums.iter_mut().enumerate() {
                    *sum = $add(*sum, $widen(row.add(register * LANES)));
                }
            }
            for (register, sum) in sums.iter().enumerate() {
                $store(to.add(tile + register * LANES), *sum);
            }
        }
    }};
}

/// For each byte, how many of its even bits and of its odd bits are set.
static SET_COUNTS: [[u8; 2]; 256] = {
    let mut table = [[0; 2]; 256];
    let mut byte = 0;
    while byte < 256 {
        table[byte] = [
            (byte & 0x55).count_ones() as u8,
            (byte & 0xaa).count_ones() as u8,
        ];
        byte += 1;
    }
    table
};

/// For each byte, the positions of its set bits, the even ones then the odd
/// ones, in order.
static SET_BITS: [[[u16; 4]; 2]; 256] = {
    let mut table = [[[0; 4]; 2]; 256];
    let mut byte = 0;
    while byte < 256 {
        let mut counts = [0; 2];
        let mut bit = 0;
        while bit < 8 {
            if byte & (1 << bit) != 0 {
                table[byte][bit % 2][counts[bit % 2]] = bit as u16;
                counts[bit % 2] += 1;
            }
            bit += 1;
        }
        byte += 1;
    }
    table
};

/// Eight weights as values.
///
/// # Safety
///
/// The processor must have NEON, and eight bytes at `row` be readable.
#[target_feature(enable = "neon")]
unsafe fn widened(row: *const i8) -> int16x8_t {
    // SAFETY: the load reads eight bytes at `row`.
    unsafe { vmovl_s8(vld1_s8(row)) }
}

/// `change_rows`, 64 values at a time in eight registers.
///
/// # Safety
///
/// The processor must have NEON, and every row lie inside `weights`, as
/// HALF weights from the row times HALF.
#[target_feature(enable = "neon")]
pub(in crate::guide::nnue) unsafe fn change_rows(
    weights: &[i8],
    from: &[i16; HALF],
    to: &mut [i16; HALF],
    removed: &[u32],
    added: &[u32],
) {
    // SAFETY: the caller keeps every row inside `weights`; the loads and
    // stores need no alignment.
    unsafe {
        change_rows_in_tiles!(
            8, 8, vld1q_s16, vst1q_s16, vaddq_s16, vsubq_s16, widened, weights, from, to, removed,
            added
        );
    }
}

/// `products`, 8 outputs at a time: a value times 128 times its pair, both
/// clipped, has the product over 512 in its low 16 bits after a shift.
///
/// # Safety
///
/// The processor must have NEON.
#[target_feature(enable = "neon")]
pub(in crate::guide::nnue) unsafe fn products(
    piece_squares: &[i16; HALF],
    threats: &[i16; HALF],
    output: &mut [u8; HALF / 2],
) {
    let (floor, ceiling) = (vdupq_n_s16(0), vdupq_n_s16(255));
    let (piece_squares, threats) = (piece_squares.as_ptr(), threats.as_ptr());
    // SAFETY: the loads read 8 values inside each part, from an index
    // below 256 or one 256 on, and the store writes 8 bytes inside
    // `output`.
    unsafe {
        let value = |at: usize| {
            let sum = vaddq_s16(vld1q_s16(piece_squares.add(at)), vld1q_s16(threats.add(at)));
            vminq_s16(vmaxq_s16(sum, floor), ceiling)
        };
        for at in (0..HALF / 2).step_by(8) {
            // Both values are at most 255, so their product is at most
            // 65025 and fits 16 bits; the shift is the divide by 512.
            let first = vreinterpretq_u16_s16(value(at));
            let second = vreinterpretq_u16_s16(value(at + HALF / 2));
            let product = vshrq_n_u16::<9>(vmulq_u16(first, second));
            vst1_u8(output.as_mut_ptr().add(at), vmovn_u16(product));
        }
    }
}

/// `Transformed::list`, 8 chunks at a time: their nonzero bits looked up as
/// indices. `Transformed` keeps its fields private, so the lists are passed
/// in and the counts returned.
///
/// # Safety
///
/// The processor must have NEON.
#[target_feature(enable = "neon")]
pub(in crate::guide::nnue) unsafe fn list(
    values: &[u8; INPUTS],
    chunks: &mut [[u16; CHUNKS / 2]; 2],
) -> [usize; 2] {
    let mut counts = [0; 2];
    let zero = vdupq_n_u32(0);
    for group in 0..INPUTS / 32 {
        // SAFETY: the loads read 32 bytes inside `values`, and the
        // stores write four indices inside each list of `chunks`:
        // before a group's indices are written, at most four per
        // earlier group are, so at most CHUNKS / 2 - 4.
        unsafe {
            let values = values.as_ptr().add(group * 32);
            let first = vreinterpretq_u32_u8(vld1q_u8(values));
            let second = vreinterpretq_u32_u8(vld1q_u8(values.add(16)));
            let nonzero = vcombine_u16(
                vmovn_u32(vshrq_n_u32::<31>(vmvnq_u32(vceqq_u32(first, zero)))),
                vmovn_u32(vshrq_n_u32::<31>(vmvnq_u32(vceqq_u32(second, zero)))),
            );
            let bytes = vmovn_u16(nonzero);
            let byte = (vget_lane_u64(vreinterpret_u64_u8(bytes), 0)
                .wrapping_mul(0x0102_0408_1020_4080)
                >> 56) as usize;
            let base = vdup_n_u16((group * 8) as u16);
            for (parity, count) in counts.iter_mut().enumerate() {
                let bits = vld1_u16(SET_BITS[byte][parity].as_ptr());
                let at = chunks[parity].as_mut_ptr().add(*count);
                vst1_u16(at, vadd_u16(bits, base));
                *count += usize::from(SET_COUNTS[byte][parity]);
            }
        }
    }
    counts
}
