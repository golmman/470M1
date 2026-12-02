//! The AVX2 kernels for the accumulator's rows and the transform: the
//! changed-rows tiles, the outputs' products and the nonzero-chunk list.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`change_rows_in_tiles`, `avx2::{widened, change_rows, products}`) and
//! `src/nnue/legacy.rs` (`avx2::list`, `SET_BITS`, `SET_COUNTS`); see
//! `PROVENANCE.md`.

use std::arch::x86_64::{
    __m256i, _mm_add_epi16, _mm_loadl_epi64, _mm_loadu_si128, _mm_set1_epi16, _mm_storel_epi64,
    _mm256_add_epi16, _mm256_castsi256_ps, _mm256_cmpeq_epi32, _mm256_cvtepi8_epi16,
    _mm256_loadu_si256, _mm256_max_epi16, _mm256_min_epi16, _mm256_movemask_ps, _mm256_mulhi_epi16,
    _mm256_packus_epi16, _mm256_permute4x64_epi64, _mm256_set1_epi16, _mm256_setzero_si256,
    _mm256_slli_epi16, _mm256_storeu_si256, _mm256_sub_epi16,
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
            let mut sums = [$load(from.add(tile).cast()); REGISTERS];
            for (register, sum) in sums.iter_mut().enumerate().skip(1) {
                *sum = $load(from.add(tile + register * LANES).cast());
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
                $store(to.add(tile + register * LANES).cast(), *sum);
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

/// Sixteen weights as values.
///
/// # Safety
///
/// The processor must have AVX2, and sixteen bytes at `row` be readable.
#[target_feature(enable = "avx2")]
unsafe fn widened(row: *const i8) -> __m256i {
    // SAFETY: the load reads sixteen bytes at `row`.
    unsafe { _mm256_cvtepi8_epi16(_mm_loadu_si128(row.cast())) }
}

/// `change_rows`, 128 values at a time in eight registers.
///
/// # Safety
///
/// The processor must have AVX2, and every row lie inside `weights`, as
/// HALF weights from the row times HALF.
#[target_feature(enable = "avx2")]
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
            16,
            8,
            _mm256_loadu_si256,
            _mm256_storeu_si256,
            _mm256_add_epi16,
            _mm256_sub_epi16,
            widened,
            weights,
            from,
            to,
            removed,
            added
        );
    }
}

/// `products`, 32 outputs at a time: a value times 128 times its pair,
/// both clipped, has the product over 512 in its high 16 bits.
///
/// # Safety
///
/// The processor must have AVX2.
#[target_feature(enable = "avx2")]
pub(in crate::guide::nnue) unsafe fn products(
    piece_squares: &[i16; HALF],
    threats: &[i16; HALF],
    output: &mut [u8; HALF / 2],
) {
    let (floor, ceiling) = (_mm256_setzero_si256(), _mm256_set1_epi16(255));
    let (piece_squares, threats) = (piece_squares.as_ptr(), threats.as_ptr());
    // SAFETY: the loads read 16 values inside each part, from an index
    // below 512 or one 512 on, and the store writes 32 bytes inside
    // `output`.
    unsafe {
        let value = |at: usize| {
            let sum = _mm256_add_epi16(
                _mm256_loadu_si256(piece_squares.add(at).cast()),
                _mm256_loadu_si256(threats.add(at).cast()),
            );
            _mm256_min_epi16(_mm256_max_epi16(sum, floor), ceiling)
        };
        let product =
            |at: usize| _mm256_mulhi_epi16(_mm256_slli_epi16::<7>(value(at)), value(at + HALF / 2));
        for at in (0..HALF / 2).step_by(32) {
            // Packing keeps to each 128-bit half, so the bytes come out
            // as the first product's first eight, the second's first
            // eight, then the second eights: the middle two swap back.
            let packed = _mm256_packus_epi16(product(at), product(at + 16));
            let ordered = _mm256_permute4x64_epi64::<0b11_01_10_00>(packed);
            _mm256_storeu_si256(output.as_mut_ptr().add(at).cast(), ordered);
        }
    }
}

/// `Transformed::list`, 32 outputs at a time: their eight chunks' nonzero
/// bits looked up as indices. `Transformed` keeps its fields private, so
/// the lists are passed in and the counts returned.
///
/// # Safety
///
/// The processor must have AVX2.
#[target_feature(enable = "avx2")]
pub(in crate::guide::nnue) unsafe fn list(
    values: &[u8; INPUTS],
    chunks: &mut [[u16; CHUNKS / 2]; 2],
) -> [usize; 2] {
    let mut counts = [0; 2];
    let zero = _mm256_setzero_si256();
    for group in 0..2 * HALF / 32 {
        // SAFETY: the load reads 32 bytes inside `values`, and the
        // stores write four indices inside each list of `chunks`:
        // before a group's indices are written, at most four per
        // earlier group are, so at most CHUNKS / 2 - 4.
        unsafe {
            let values = values.as_ptr().add(group * 32);
            let zeros = _mm256_cmpeq_epi32(_mm256_loadu_si256(values.cast()), zero);
            let byte = !_mm256_movemask_ps(_mm256_castsi256_ps(zeros)) as usize & 0xff;
            let base = _mm_set1_epi16((group * 8) as i16);
            for (parity, count) in counts.iter_mut().enumerate() {
                let bits = _mm_loadl_epi64(SET_BITS[byte][parity].as_ptr().cast());
                let at = chunks[parity].as_mut_ptr().add(*count);
                _mm_storel_epi64(at.cast(), _mm_add_epi16(bits, base));
                *count += usize::from(SET_COUNTS[byte][parity]);
            }
        }
    }
    counts
}
