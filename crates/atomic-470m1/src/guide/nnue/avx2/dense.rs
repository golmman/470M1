//! The AVX2 kernels for the dense stacks: the first layer over the nonzero
//! chunks, the later layers and both kinds of activation.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`avx2::{first_layer, later_layers, activations}`); see `PROVENANCE.md`.

use std::arch::x86_64::{
    __m256i, _mm_add_epi32, _mm_cvtsi32_si128, _mm_cvtsi128_si32, _mm_loadu_si128,
    _mm_shuffle_epi32, _mm_storeu_si128, _mm256_add_epi32, _mm256_castsi256_si128,
    _mm256_extracti128_si256, _mm256_hadd_epi32, _mm256_loadu_si256, _mm256_madd_epi16,
    _mm256_maddubs_epi16, _mm256_max_epi8, _mm256_mulhi_epi16, _mm256_packs_epi16,
    _mm256_packs_epi32, _mm256_permutevar8x32_epi32, _mm256_set1_epi16, _mm256_set1_epi32,
    _mm256_setr_epi32, _mm256_setzero_si256, _mm256_sra_epi32, _mm256_srl_epi16,
    _mm256_storeu_si256,
};

use super::super::shared::{CHUNKS, Transformed};
use super::super::stacks::{FC0, FC1, LAST, Stack, WEIGHT_SCALE_BITS};

/// `first_layer`: each nonzero chunk's four inputs, repeated, against its
/// 32 outputs' weights, eight outputs a register, the even chunks and the
/// odd ones into separate sums, so that they need not wait on each other.
/// Inputs are at most 127, so the products' pairs fit 16 bits.
///
/// # Safety
///
/// The processor must have AVX2.
#[target_feature(enable = "avx2")]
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
    let mut first = [_mm256_setzero_si256(); FC0 / 8];
    let mut second = [_mm256_setzero_si256(); FC0 / 8];
    let ones = _mm256_set1_epi16(1);
    // Adds a chunk's four inputs times its 32 outputs' weights to
    // `totals`, eight outputs each: the products summed in pairs, then
    // the pairs in fours.
    let products = |totals: &mut [__m256i; FC0 / 8], chunk: u16| {
        let chunk = usize::from(chunk);
        assert!(
            chunk < CHUNKS,
            "invariant: a listed chunk lies inside values"
        );
        // SAFETY: the chunk is below CHUNKS, so the loads read 4 bytes
        // inside `values` and 128 inside `weights`.
        unsafe {
            let inputs = transformed.values.as_ptr().add(chunk * 4).cast::<i32>();
            let x = _mm256_set1_epi32(inputs.read_unaligned());
            let rows = weights.as_ptr().add(chunk * FC0 * 4);
            for (eight, total) in totals.iter_mut().enumerate() {
                let row = _mm256_loadu_si256(rows.add(eight * 32).cast());
                let pairs = _mm256_maddubs_epi16(x, row);
                *total = _mm256_add_epi32(*total, _mm256_madd_epi16(pairs, ones));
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
    for (eight, (first, second)) in first.into_iter().zip(second).enumerate() {
        // SAFETY: `sums` has 32 values, eight per register.
        unsafe {
            let at = sums.as_mut_ptr().add(eight * 8).cast::<__m256i>();
            let total = _mm256_add_epi32(first, second);
            _mm256_storeu_si256(at, _mm256_add_epi32(_mm256_loadu_si256(at), total));
        }
    }
}

/// `later_layers`: the activations of 32 sums at a time, and the dense
/// layers 32 inputs at a time, their products with the weights summed in
/// pairs, then the pairs in fours, as `first_layer` takes them; four
/// outputs' fours are added up across registers.
///
/// # Safety
///
/// The processor must have AVX2.
#[target_feature(enable = "avx2")]
pub(in crate::guide::nnue) unsafe fn later_layers(stack: &Stack, sums: &[i32; FC0]) -> i32 {
    assert!(
        stack.w1.len() == FC1 * 2 * FC0,
        "invariant: every second-layer output has a row"
    );
    let ones = _mm256_set1_epi16(1);
    let mut inputs = [0u8; LAST];
    let mut second = [0i32; FC1];
    // SAFETY: `sums` and `second` hold 32 values, `inputs` and `w2` 128
    // bytes, of which each layer's activations take 64, and each row of
    // `w1` 64.
    let total = unsafe {
        let fours = |inputs: *const u8, weights: *const i8| {
            let pairs = _mm256_maddubs_epi16(
                _mm256_loadu_si256(inputs.cast()),
                _mm256_loadu_si256(weights.cast()),
            );
            _mm256_madd_epi16(pairs, ones)
        };
        activations(sums.as_ptr(), WEIGHT_SCALE_BITS + 1, inputs.as_mut_ptr());
        for four in 0..FC1 / 4 {
            let rows = stack.w1.as_ptr().add(four * 4 * 2 * FC0);
            let row = |index: usize| {
                let weights = rows.add(index * 2 * FC0);
                _mm256_add_epi32(
                    fours(inputs.as_ptr(), weights),
                    fours(inputs.as_ptr().add(32), weights.add(32)),
                )
            };
            let outputs = _mm256_hadd_epi32(
                _mm256_hadd_epi32(row(0), row(1)),
                _mm256_hadd_epi32(row(2), row(3)),
            );
            let outputs = _mm_add_epi32(
                _mm256_castsi256_si128(outputs),
                _mm256_extracti128_si256::<1>(outputs),
            );
            let biases = _mm_loadu_si128(stack.b1.as_ptr().add(four * 4).cast());
            let at = second.as_mut_ptr().add(four * 4);
            _mm_storeu_si128(at.cast(), _mm_add_epi32(outputs, biases));
        }
        activations(
            second.as_ptr(),
            WEIGHT_SCALE_BITS,
            inputs.as_mut_ptr().add(2 * FC0),
        );
        let mut total = _mm256_setzero_si256();
        for at in (0..LAST).step_by(32) {
            let products = fours(inputs.as_ptr().add(at), stack.w2.as_ptr().add(at));
            total = _mm256_add_epi32(total, products);
        }
        total
    };
    let halves = _mm_add_epi32(
        _mm256_castsi256_si128(total),
        _mm256_extracti128_si256::<1>(total),
    );
    let pairs = _mm_add_epi32(halves, _mm_shuffle_epi32::<0b01_00_11_10>(halves));
    let output = _mm_cvtsi128_si32(_mm_add_epi32(
        pairs,
        _mm_shuffle_epi32::<0b10_11_00_01>(pairs),
    ));
    stack
        .b2
        .wrapping_add(output)
        .wrapping_add(sums[FC0 - 2])
        .wrapping_sub(sums[FC0 - 1])
}

/// Both activations of 32 sums, into 64 bytes: `squared`'s, then
/// `clipped`'s. The sums are first saturated to 16 bits, beyond which a
/// square is over 127 and a clipped sum 127 or 0 anyway; a square's high
/// 16 bits are then shifted down, and saturation to a byte clips.
///
/// # Safety
///
/// The processor must have AVX2, 32 values be readable at `sums` and 64
/// bytes writable at `output`.
#[target_feature(enable = "avx2")]
unsafe fn activations(sums: *const i32, bits: u32, output: *mut u8) {
    // Packing keeps to each 128-bit half, so the bytes come out as the
    // four registers' first fours, then their second fours.
    let order = _mm256_setr_epi32(0, 4, 1, 5, 2, 6, 3, 7);
    let by_bits = _mm_cvtsi32_si128(bits as i32);
    let by_square = _mm_cvtsi32_si128(2 * bits as i32 + 7 - 16);
    // SAFETY: the loads read 32 values at `sums`, and the stores write
    // 64 bytes at `output`.
    unsafe {
        let sum = |eight: usize| _mm256_loadu_si256(sums.add(eight * 8).cast());
        let squares = |first: __m256i, second: __m256i| {
            let words = _mm256_packs_epi32(first, second);
            _mm256_srl_epi16(_mm256_mulhi_epi16(words, words), by_square)
        };
        let squared = _mm256_packs_epi16(squares(sum(0), sum(1)), squares(sum(2), sum(3)));
        let shifted = |eight: usize| _mm256_sra_epi32(sum(eight), by_bits);
        let clipped = _mm256_max_epi8(
            _mm256_packs_epi16(
                _mm256_packs_epi32(shifted(0), shifted(1)),
                _mm256_packs_epi32(shifted(2), shifted(3)),
            ),
            _mm256_setzero_si256(),
        );
        _mm256_storeu_si256(output.cast(), _mm256_permutevar8x32_epi32(squared, order));
        _mm256_storeu_si256(
            output.add(32).cast(),
            _mm256_permutevar8x32_epi32(clipped, order),
        );
    }
}
