//! The pruned network's `Board`: the pieces a first layer was computed from.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`Board`; `atomic-movegen` vocabulary); see `PROVENANCE.md`.

use crate::board::{Color, Position};
use crate::types::{Bitboard, Role, Square, attacks};

use super::inputs::{self, BISHOP, KING, KNIGHT, PAWN, QUEEN, ROOK, WHITE};
use super::threats::squares;

#[derive(Clone)]

pub(super) struct Board {
    pub(super) squares: [u8; 64],
    pub(super) roles: [u64; 7],
    pub(super) white: u64,
}

impl Board {
    pub(super) fn of(pos: &Position) -> Board {
        let mut roles = [0; 7];
        for role in [
            Role::Pawn,
            Role::Knight,
            Role::Bishop,
            Role::Rook,
            Role::Queen,
            Role::Commoner,
        ] {
            roles[role as usize + 1] = pos.by_role(role).0;
        }
        let mut squares = [0; 64];
        for (index, slot) in squares.iter_mut().enumerate() {
            let square = Square::from_u8(index as u8);
            if let Some(piece) = pos.piece_at(square)
                && let (Some(role), Some(color)) = (piece.type_of(), piece.color())
            {
                *slot = inputs::code(role, color == Color::White);
            }
        }
        Board {
            squares,
            roles,
            white: pos.by_color(Color::White).0,
        }
    }

    pub(super) fn occupied(&self) -> u64 {
        self.roles[PAWN]
            | self.roles[KNIGHT]
            | self.roles[BISHOP]
            | self.roles[ROOK]
            | self.roles[QUEEN]
            | self.roles[KING]
    }

    fn of_side(&self, side: usize) -> u64 {
        if side == WHITE {
            self.white
        } else {
            self.occupied() & !self.white
        }
    }

    /// A side's king's square, or a1 without a king: such positions have
    /// ended, and the engine never evaluates them.
    pub(super) fn king(&self, side: usize) -> usize {
        (self.roles[KING] & self.of_side(side)).trailing_zeros() as usize & 63
    }

    /// The block of a side's piece-square inputs: 2 if the other side has a
    /// queen, else 1 if the board holds a rook or a queen, else 0.
    pub(super) fn block(&self, side: usize) -> usize {
        if self.roles[QUEEN] & self.of_side(side ^ 1) != 0 {
            2
        } else {
            usize::from(self.roles[ROOK] | self.roles[QUEEN] != 0)
        }
    }

    /// White's pawns, and Black's.
    pub(super) fn pawns(&self) -> (u64, u64) {
        let pawns = self.roles[PAWN];
        (pawns & self.white, pawns & !self.white)
    }

    /// The squares a square's piece threatens: the pieces it attacks that
    /// its role has inputs with. Kings threaten nothing and nothing
    /// threatens them, a pawn only knights and rooks, and bishops and rooks
    /// no queens.
    pub(super) fn row(&self, square: usize) -> u64 {
        let code = self.squares[square];
        let at = Square::from_u8(square as u8);
        let occupied = Bitboard(self.occupied());
        let lesser = self.roles[PAWN] | self.roles[KNIGHT] | self.roles[BISHOP] | self.roles[ROOK];
        match usize::from(code & 7) {
            PAWN => {
                let color = if code & 8 != 0 {
                    Color::White
                } else {
                    Color::Black
                };
                attacks::pawn_attacks(color, at).0 & (self.roles[KNIGHT] | self.roles[ROOK])
            }
            KNIGHT => attacks::knight_attacks(at).0 & (lesser | self.roles[QUEEN]),
            BISHOP => attacks::bishop_attacks(at, occupied).0 & lesser,
            ROOK => attacks::rook_attacks(at, occupied).0 & lesser,
            QUEEN => attacks::queen_attacks(at, occupied).0 & (lesser | self.roles[QUEEN]),
            _ => 0,
        }
    }

    /// The pieces attacking any of `targets`, pieces or not, but the kings.
    pub(super) fn attackers(&self, targets: u64) -> u64 {
        let occupied = Bitboard(self.occupied());
        let (white_pawns, black_pawns) = self.pawns();
        let diagonal = self.roles[BISHOP] | self.roles[QUEEN];
        let straight = self.roles[ROOK] | self.roles[QUEEN];
        let mut attackers = 0;
        for target in squares(targets) {
            let at = Square::from_u8(target as u8);
            attackers |= attacks::knight_attacks(at).0 & self.roles[KNIGHT]
                | attacks::pawn_attacks(Color::White, at).0 & black_pawns
                | attacks::pawn_attacks(Color::Black, at).0 & white_pawns
                | attacks::bishop_attacks(at, occupied).0 & diagonal
                | attacks::rook_attacks(at, occupied).0 & straight;
        }
        attackers
    }

    /// The layer stack of a position with `us` to move, among the 192: by
    /// its number of pieces, by which sides have a queen, by whether its
    /// pawns stand on both halves of the board, one or none, and by whether
    /// a side has two officers, pieces other than pawns and kings.
    pub(super) fn stack(&self, us: usize) -> usize {
        let occupied = self.occupied();
        let pieces = (occupied.count_ones() as usize).clamp(1, 32);
        let queens = |side: usize| usize::from(self.roles[QUEEN] & self.of_side(side) != 0);
        const QUEEN_SIDE: u64 = 0x0f0f_0f0f_0f0f_0f0f;
        let pawns = self.roles[PAWN];
        let layout = if pawns == 0 {
            2
        } else if pawns & QUEEN_SIDE != 0 && pawns & !QUEEN_SIDE != 0 {
            0
        } else {
            1
        };
        let officers = occupied & !(pawns | self.roles[KING]);
        let most = (officers & self.white)
            .count_ones()
            .max((officers & !self.white).count_ones());
        ((((pieces - 1) / 4 * 4 + 2 * queens(us) + queens(us ^ 1)) * 3) + layout) * 2
            + usize::from(most >= 2)
    }
}

#[cfg(test)]
mod tests {
    use super::Board;
    use crate::position;

    #[test]
    fn a_board_carries_the_pieces_codes() {
        let pos = position("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        let board = Board::of(&pos);
        assert_eq!(board.roles[1].count_ones(), 16);
        assert_eq!(board.roles[6].count_ones(), 2);
        assert_eq!(board.king(super::inputs::WHITE), 4);
    }
}
