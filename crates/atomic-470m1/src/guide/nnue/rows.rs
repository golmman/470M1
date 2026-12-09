//! The pruned network's threat and piece-square sums recomputed from scratch.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`sum_threats`, `restart_piece_squares`; portable only); see
//! `PROVENANCE.md`.

use super::accumulator::{Accumulator, List, RefreshCache, change_rows};
use super::inputs::{self, BLOCK, THREATS};
use super::shared::{HALF, changed_squares};
use super::stacks::Network;
use super::threats::{self, squares};

impl Network {
    /// A side's threats' and pairs' sums from scratch, from the rows of
    /// attacked squares.
    pub(super) fn sum_threats(&self, side: usize, accumulator: &mut Accumulator) {
        let board = &accumulator.board;
        let orient = inputs::orientation(side, board.king(side));
        let mut rows = List::new();
        for from in squares(board.occupied()) {
            for to in squares(accumulator.rows[from]) {
                let (attacker, attacked) = (board.squares[from], board.squares[to]);
                let row = threats::threat(side, orient, attacker, from, to, attacked);
                rows.push_if(row, (row as usize) < THREATS);
            }
        }
        let (white, black) = board.pawns();
        threats::pairs(side, orient, white | black, white, black, &mut rows);
        change_rows(
            self.threats.get(),
            &[0; HALF],
            &mut accumulator.threats[side],
            &[],
            rows.as_slice(),
        );
    }

    /// A side's piece-square sums without its parent's: from the cache's
    /// entry for its block and its king's square, brought up to date by the
    /// squares that differ, or without a cache from the biases.
    pub(super) fn restart_piece_squares(
        &self,
        side: usize,
        accumulator: &mut Accumulator,
        cache: Option<&mut RefreshCache>,
    ) {
        let board = &accumulator.board;
        let (king, block) = (board.king(side), board.block(side));
        let mut entry = cache.map(|cache| &mut cache.entries[(block * 2 + side) * 64 + king]);
        let (from, before): (&[i16; HALF], &[u8; 64]) = match &entry {
            Some(entry) => (&entry.values, &entry.squares),
            None => (&self.biases, &[0; 64]),
        };
        let (mut removed, mut added) = (List::new(), List::new());
        let start = (block * BLOCK) as u32;
        for square in squares(changed_squares(before, &board.squares)) {
            let (old, new) = (before[square], board.squares[square]);
            removed.push_if(
                start + inputs::piece_square(side, king, square, old),
                old != 0,
            );
            added.push_if(
                start + inputs::piece_square(side, king, square, new),
                new != 0,
            );
        }
        change_rows(
            self.piece_squares.get(),
            from,
            &mut accumulator.piece_squares[side],
            removed.as_slice(),
            added.as_slice(),
        );
        if let Some(entry) = &mut entry {
            entry.values = accumulator.piece_squares[side];
            entry.squares = board.squares;
        }
    }
}
