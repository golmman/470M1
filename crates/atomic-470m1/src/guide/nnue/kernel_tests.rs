//! The kernel test: every dispatcher gives, with the processor's vectors,
//! what its `*_portable` twin gives.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs` (test
//! `kernels_as_portable`) and `src/nnue/legacy.rs` (test `Random`); see
//! `PROVENANCE.md`.

use super::accumulator::{change_rows, change_rows_portable};
use super::shared::{HALF, INPUTS, Transformed};
use super::stacks::{
    FC0, FC1, Stack, first_layer, first_layer_portable, later_layers, later_layers_portable,
};
use super::transform::{products, products_portable};

/// A xorshift generator for test inputs.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// Each kernel gives, with the processor's vectors, what the plain code
/// gives: rows of weights taken away and added, the products of the
/// first layer's values in and out of their clipped range, the nonzero
/// chunks listed, and the dense layers over inputs of any sparsity and
/// sums of any size.
#[test]
fn kernels_as_portable() {
    let mut random = Random(0x2545_f491_4f6c_dd1d);
    let rows = 96;
    let weights: Vec<i8> = (0..rows * HALF).map(|_| random.next() as i8).collect();
    for trial in 0..300 {
        let from: [i16; HALF] = std::array::from_fn(|_| random.next() as i16);
        let mut list = |most: u64| -> Vec<u32> {
            let count = random.next() % (most + 1);
            (0..count)
                .map(|_| (random.next() % rows as u64) as u32)
                .collect()
        };
        let (removed, added) = (list(trial % 50), list(trial % 70));
        let (mut vector, mut plain) = ([0; HALF], [0; HALF]);
        change_rows(&weights, &from, &mut vector, &removed, &added);
        change_rows_portable(&weights, &from, &mut plain, &removed, &added);
        assert_eq!(vector, plain, "trial {trial}");
    }
    for trial in 0..2000 {
        // Sums around the clipped range, far from it, and wrapping.
        let spread = [600, 3000, 70_000][trial % 3];
        let mut part = || -> [i16; HALF] {
            std::array::from_fn(|_| ((random.next() % spread) as i64 - spread as i64 / 2) as i16)
        };
        let (piece_squares, threats) = (part(), part());
        let (mut vector, mut plain) = ([0; HALF / 2], [0; HALF / 2]);
        products(&piece_squares, &threats, &mut vector);
        products_portable(&piece_squares, &threats, &mut plain);
        assert_eq!(vector, plain, "trial {trial}");
    }
    let stack = Stack {
        b0: [0; FC0],
        w0: (0..FC0 * INPUTS).map(|_| random.next() as i8).collect(),
        b1: std::array::from_fn(|_| (random.next() % 20_001) as i32 - 10_000),
        w1: (0..FC1 * 2 * FC0).map(|_| random.next() as i8).collect(),
        b2: -1234,
        w2: std::array::from_fn(|_| random.next() as i8),
    };
    for trial in 0..3000 {
        // Outputs of the first layer, at most 127, a chunk of four in
        // `trial % 9 + 1` not zero.
        let mut transformed = Transformed::default();
        for chunk in transformed.values.as_chunks_mut::<4>().0 {
            if random.next().is_multiple_of(trial % 9 + 1) {
                *chunk = (random.next() as u32 & 0x7f7f_7f7f).to_le_bytes();
            }
        }
        transformed.list();
        // The chunks listed: the entries beyond the counts are
        // unobservable and may differ.
        let mut plain_listed = Transformed::default();
        plain_listed.values = transformed.values;
        plain_listed.list_portable();
        assert_eq!(
            transformed.nonzero(),
            plain_listed.nonzero(),
            "trial {trial}"
        );
        let biases: [i32; FC0] = std::array::from_fn(|_| random.next() as i32 >> 12);
        let (mut vector, mut plain) = (biases, biases);
        first_layer(&stack.w0, &transformed, &mut vector);
        first_layer_portable(&stack.w0, &transformed, &mut plain);
        assert_eq!(vector, plain, "trial {trial}");
        // Sums as the first layer gives them, small ones, and any.
        let sums = match trial % 3 {
            0 => plain,
            1 => plain.map(|sum| sum >> 9),
            _ => std::array::from_fn(|_| random.next() as i32),
        };
        assert_eq!(
            later_layers(&stack, &sums),
            later_layers_portable(&stack, &sums),
            "trial {trial}"
        );
    }
}
