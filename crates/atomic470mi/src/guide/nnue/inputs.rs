//! The pruned network's inputs: K32H3's piece-square rows, FullThreats' rows,
//! and PP_3Wide's pawn pairs.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (input tables, `reach`, `threat`, `pairs`, portable only; shakmaty's
//! vocabulary replaced by `atomic-movegen`); see `PROVENANCE.md`.

use crate::types::{Color, Role};

/// The internal role codes, as the network file numbers them: a pawn is 1,
/// a commoner 6, and White's pieces carry bit 3.
pub(super) const PAWN: usize = 1;
pub(super) const KNIGHT: usize = 2;
pub(super) const BISHOP: usize = 3;
pub(super) const ROOK: usize = 4;
pub(super) const QUEEN: usize = 5;
pub(super) const KING: usize = 6;

pub(super) const WHITE: usize = Color::White as usize;

/// The threat inputs, then the pawn pairs', whose rows follow theirs.
pub(super) const THREATS: usize = 59_808;
pub(super) const PAIRS: usize = 96 * 95 / 2;
/// The piece-square inputs of a block: 32 king buckets of 11 planes.
pub(super) const BLOCK: usize = 32 * 11 * 64;
pub(super) const BLOCKS: usize = 3;
/// The most rows a list holds: 8 threats from each of 64 squares, or every
/// threat of a board with every pair of its pawns.
pub(super) const LISTED: usize = 640;

/// What turns a square into the one a side's inputs see: Black's board is
/// flipped, and a board whose king is on files a to d is mirrored.
pub(super) const fn orientation(side: usize, king: usize) -> usize {
    (if king & 7 < 4 { 7 } else { 0 }) ^ (if side == WHITE { 0 } else { 56 })
}

/// For each side, square of its king and piece code, what a square is xored
/// with to give the piece's input in its block: the orientation in the low
/// six bits, above them the king's bucket and the piece's plane, the side's
/// own pieces of a role, then the other side's, and both kings in the last.
static PIECE_SQUARES: [[[u16; 16]; 64]; 2] = {
    let mut table = [[[0; 16]; 64]; 2];
    let mut side = 0;
    while side < 2 {
        let mut king = 0;
        while king < 64 {
            let seen = king ^ (if side == WHITE { 0 } else { 56 });
            let (rank, file) = (seen >> 3, seen & 7);
            let bucket = (7 - rank) * 4 + if file < 4 { file } else { 7 - file };
            let mut code = 0;
            while code < 16 {
                let (role, white) = (code & 7, code & 8 != 0);
                if role >= PAWN && role <= KING {
                    let plane = if role == KING {
                        10
                    } else {
                        2 * (role - 1) + (white != (side == WHITE)) as usize
                    };
                    table[side][king][code] =
                        ((bucket * 11 + plane) * 64 + orientation(side, king)) as u16;
                }
                code += 1;
            }
            king += 1;
        }
        side += 1;
    }
    table
};

/// whose king is on `king`.
pub(super) fn piece_square(side: usize, king: usize, square: usize, code: u8) -> u32 {
    (square ^ usize::from(PIECE_SQUARES[side][king][usize::from(code & 15)])) as u32
}

/// The role code a piece of ours has, for the board's `squares` and
/// `roles` arrays.
pub(super) fn code(role: Role, white: bool) -> u8 {
    (role as u8 + 1) | if white { 8 } else { 0 }
}
