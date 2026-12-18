//! The pruned network's first layer and its refresh cache.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`Accumulator`, `RefreshCache`, `change_rows`, `List`; the AVX2 kernel
//! is in `avx2/`); see `PROVENANCE.md`.

use std::mem::MaybeUninit;

use super::board::Board;
use super::format::PRUNED;
use super::inputs::BLOCKS;
use super::shared::HALF;
use super::stacks::Network;
use crate::guide::Error;
use crate::guide::state::{Reader, Writer};

pub struct Accumulator {
    /// The format the accumulator belongs to, so a network of another one is
    /// a typed error rather than a wrong value.
    pub(super) version: u32,
    /// The biases and the pieces' rows.
    pub(super) piece_squares: [[i16; HALF]; 2],
    /// The threats' and the pawn pairs' rows.
    pub(super) threats: [[i16; HALF]; 2],
    pub(super) board: Board,
    /// For each square, the squares its piece threatens.
    pub(super) rows: [u64; 64],
}

impl Default for Accumulator {
    fn default() -> Accumulator {
        Accumulator {
            version: PRUNED,
            piece_squares: [[0; HALF]; 2],
            threats: [[0; HALF]; 2],
            board: Board {
                squares: [0; 64],
                roles: [0; 7],
                white: 0,
            },
            rows: [0; 64],
        }
    }
}

/// The piece-square sums last computed for each block, side and square of
/// its king, with the squares they were computed from, as Stockfish's
/// refresh cache keeps them: a side whose own king moved starts from its new
/// square's entry and changes only the squares that differ. One a search.
pub struct RefreshCache {
    pub(super) entries: Vec<CacheEntry>,
}

#[derive(Clone)]
pub(super) struct CacheEntry {
    pub(super) values: [i16; HALF],
    pub(super) squares: [u8; 64],
}

impl RefreshCache {
    /// Every entry starts as the empty board's: the biases alone.
    pub(crate) fn new(network: &Network) -> RefreshCache {
        let empty = CacheEntry {
            values: *network.biases,
            squares: [0; 64],
        };
        RefreshCache {
            entries: vec![empty; BLOCKS * 2 * 64],
        }
    }
}

impl Accumulator {
    /// Appends this accumulator's state for a checkpoint.
    pub(crate) fn save_state(&self, out: &mut Writer) {
        out.u32(self.version);
        for side in &self.piece_squares {
            for &value in side {
                out.i16(value);
            }
        }
        for side in &self.threats {
            for &value in side {
                out.i16(value);
            }
        }
        out.bytes(&self.board.squares);
        for &role in &self.board.roles {
            out.u64(role);
        }
        out.u64(self.board.white);
        for &row in &self.rows {
            out.u64(row);
        }
    }

    /// Reads an accumulator saved by `save_state`.
    pub(crate) fn load_state(input: &mut Reader<'_>) -> Result<Accumulator, Error> {
        let version = input.u32()?;
        if version != PRUNED {
            return Err(Error::State(format!(
                "network version {version} does not match {}",
                PRUNED
            )));
        }
        let mut accumulator = Accumulator::default();
        for side in &mut accumulator.piece_squares {
            for value in side {
                *value = input.i16()?;
            }
        }
        for side in &mut accumulator.threats {
            for value in side {
                *value = input.i16()?;
            }
        }
        accumulator.board.squares.copy_from_slice(input.bytes(64)?);
        for role in &mut accumulator.board.roles {
            *role = input.u64()?;
        }
        accumulator.board.white = input.u64()?;
        for row in &mut accumulator.rows {
            *row = input.u64()?;
        }
        Ok(accumulator)
    }
}

impl RefreshCache {
    /// Appends the refresh cache's entries for a checkpoint.
    pub(crate) fn save_state(&self, out: &mut Writer) {
        out.u64(self.entries.len() as u64);
        for entry in &self.entries {
            for &value in &entry.values {
                out.i16(value);
            }
            out.bytes(&entry.squares);
        }
    }

    /// Reads a refresh cache saved by `save_state`.
    pub(crate) fn load_state(input: &mut Reader<'_>) -> Result<RefreshCache, Error> {
        let count = input.u64()?;
        let expected = BLOCKS * 2 * 64;
        if count != expected as u64 {
            return Err(Error::State(format!(
                "refresh cache has {count} entries, expected {expected}"
            )));
        }
        let mut entries = Vec::with_capacity(expected);
        for _ in 0..expected {
            let mut values = [0; HALF];
            for value in &mut values {
                *value = input.i16()?;
            }
            let mut squares = [0; 64];
            squares.copy_from_slice(input.bytes(64)?);
            entries.push(CacheEntry { values, squares });
        }
        Ok(RefreshCache { entries })
    }
}

/// A side's values, `to`: those of `from` less the rows `removed` plus the
/// rows `added`, of HALF weights each. Sums wrap, so the values are those
/// of applying the rows one after the other, in any order.
pub(super) fn change_rows(
    weights: &[i8],
    from: &[i16; HALF],
    to: &mut [i16; HALF],
    removed: &[u32],
    added: &[u32],
) {
    assert!(
        removed
            .iter()
            .chain(added)
            .all(|&row| (row as usize + 1) * HALF <= weights.len()),
        "invariant: every network row lies inside its weights"
    );
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor has AVX2, and every row lies inside
        // `weights`.
        unsafe { super::avx2::change_rows(weights, from, to, removed, added) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon") {
        // SAFETY: the processor has NEON, and every row lies inside
        // `weights`.
        unsafe { super::neon::change_rows(weights, from, to, removed, added) };
        return;
    }
    change_rows_portable(weights, from, to, removed, added);
}

/// `change_rows` one row after the other.
pub(super) fn change_rows_portable(
    weights: &[i8],
    from: &[i16; HALF],
    to: &mut [i16; HALF],
    removed: &[u32],
    added: &[u32],
) {
    *to = *from;
    for &row in removed {
        let row = &weights[row as usize * HALF..(row as usize + 1) * HALF];
        for (value, &weight) in to.iter_mut().zip(row) {
            *value = value.wrapping_sub(i16::from(weight));
        }
    }
    for &row in added {
        let row = &weights[row as usize * HALF..(row as usize + 1) * HALF];
        for (value, &weight) in to.iter_mut().zip(row) {
            *value = value.wrapping_add(i16::from(weight));
        }
    }
}

/// Rows of weights to take away or to add: up to LISTED, unwritten beyond
/// its length.
pub(super) struct List {
    rows: [MaybeUninit<u32>; super::inputs::LISTED],
    len: usize,
}

impl List {
    /// An empty list. Only its length is written: built as a value, the
    /// whole list would be filled with zeros.
    #[inline(always)]
    pub(super) fn new() -> List {
        let mut list = MaybeUninit::<List>::uninit();
        // SAFETY: the length is written, and the rows need no value.
        unsafe {
            (&raw mut (*list.as_mut_ptr()).len).write(0);
            list.assume_init()
        }
    }

    /// Adds a row if `keep`, without a branch on it.
    pub(super) fn push_if(&mut self, row: u32, keep: bool) {
        self.rows[self.len].write(row);
        self.len += usize::from(keep);
    }

    pub(super) fn as_slice(&self) -> &[u32] {
        // SAFETY: the first `len` rows are written, and a written
        // MaybeUninit<u32> is a u32.
        unsafe { std::slice::from_raw_parts(self.rows.as_ptr().cast(), self.len) }
    }
}
