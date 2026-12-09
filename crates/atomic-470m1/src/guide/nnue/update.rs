//! The pruned network's first layer follows a move: refresh, update and the
//! row changes.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`refresh`, `update`, `update_quiet`, `follow`, `restart`, `sum_threats`,
//! `restart_piece_squares`; portable only); see `PROVENANCE.md`.

use crate::board::Position;
use crate::types::Square;

use super::accumulator::{Accumulator, List, RefreshCache, change_rows};
use super::board::Board;
use super::format::PRUNED;
use super::inputs::{self, BLOCK, KING, THREATS};
use super::shared::changed_squares;
use super::stacks::Network;
use super::threats::{self, squares};
use crate::guide::Error;

/// The most squares a move changes: a capture's two and the eight beside it.
const MOVED: usize = 10;

impl Network {
    /// Computes a position's first layer from scratch.
    pub fn refresh(&self, pos: &Position, accumulator: &mut Accumulator) -> Result<(), Error> {
        Self::same(accumulator)?;
        accumulator.board = Board::of(pos);
        self.restart(accumulator, None);
        Ok(())
    }

    /// Computes a position's first layer from its parent's: the rows of the
    /// pieces, threats and pawn pairs that changed. A side whose own king
    /// moved, or whose block changed, starts its piece-square sums from the
    /// cache's entry for the king's square, and one whose king crossed the
    /// middle of the board, which mirrors its inputs, sums its threats and
    /// pairs again.
    pub fn update(
        &self,
        parent: &Accumulator,
        pos: &Position,
        accumulator: &mut Accumulator,
        cache: &mut RefreshCache,
    ) -> Result<(), Error> {
        Self::same(parent)?;
        Self::same(accumulator)?;
        accumulator.board = Board::of(pos);
        let changed = changed_squares(&parent.board.squares, &accumulator.board.squares);
        if changed.count_ones() as usize <= MOVED {
            self.follow(parent, accumulator, changed, Some(cache));
        } else {
            // Not a move from its parent.
            self.restart(accumulator, Some(cache));
        }
        Ok(())
    }

    /// A quiet move's first layer from its parent's, for a piece other than
    /// a king. The same values as `update`, without building the position.
    pub fn update_quiet(
        &self,
        parent: &Accumulator,
        from: Square,
        to: Square,
        accumulator: &mut Accumulator,
    ) -> Result<(), Error> {
        Self::same(parent)?;
        Self::same(accumulator)?;
        let (from, to) = (from as usize, to as usize);
        let code = parent.board.squares[from];
        debug_assert!(code != 0 && usize::from(code & 7) != KING);
        debug_assert!(parent.board.squares[to] == 0);
        let moved = 1u64 << from | 1 << to;
        let board = &mut accumulator.board;
        board.clone_from(&parent.board);
        board.squares[from] = 0;
        board.squares[to] = code;
        board.roles[usize::from(code & 7)] ^= moved;
        if code & 8 != 0 {
            board.white ^= moved;
        }
        self.follow(parent, accumulator, moved, None);
        Ok(())
    }

    fn same(accumulator: &Accumulator) -> Result<(), Error> {
        if accumulator.version == PRUNED {
            Ok(())
        } else {
            Err(Error::Mixed)
        }
    }

    /// A first layer whose board is set, from its parent's, whose board
    /// differs on the squares `changed`.
    fn follow(
        &self,
        parent: &Accumulator,
        accumulator: &mut Accumulator,
        changed: u64,
        mut cache: Option<&mut RefreshCache>,
    ) {
        let (before, after) = (&parent.board, &accumulator.board);
        let kings = [after.king(0), after.king(1)];
        let orients = [
            inputs::orientation(0, kings[0]),
            inputs::orientation(1, kings[1]),
        ];
        // A side's threats and pairs follow from the parent's while its
        // inputs are oriented alike.
        let follows =
            [0, 1].map(|side| orients[side] == inputs::orientation(side, before.king(side)));
        let mut removed = [List::new(), List::new()];
        let mut added = [List::new(), List::new()];
        // The rows that may differ: those of the changed squares, and of
        // the pieces that attacked one. A piece that attacks one only after
        // the move attacked another before it, the one that stood in its
        // way or the one it left.
        accumulator.rows = parent.rows;
        for from in squares(changed | before.attackers(changed)) {
            let (old, new) = (parent.rows[from], after.row(from));
            accumulator.rows[from] = new;
            // A threat stays if neither of its squares changed.
            let stays = if changed >> from & 1 != 0 {
                0
            } else {
                old & new & !changed
            };
            for (list, board, threats) in [
                (&mut removed, before, old & !stays),
                (&mut added, after, new & !stays),
            ] {
                let attacker = board.squares[from];
                for to in squares(threats) {
                    let attacked = board.squares[to];
                    for side in 0..2 {
                        let row =
                            threats::threat(side, orients[side], attacker, from, to, attacked);
                        list[side].push_if(row, follows[side] && (row as usize) < THREATS);
                    }
                }
            }
        }
        let (pawns_before, pawns_after) = (before.pawns(), after.pawns());
        if pawns_before != pawns_after {
            let gone = (pawns_before.0 & !pawns_after.0) | (pawns_before.1 & !pawns_after.1);
            let come = (pawns_after.0 & !pawns_before.0) | (pawns_after.1 & !pawns_before.1);
            for side in 0..2 {
                if follows[side] {
                    let orient = orients[side];
                    let (white, black) = pawns_before;
                    threats::pairs(side, orient, gone, white, black, &mut removed[side]);
                    let (white, black) = pawns_after;
                    threats::pairs(side, orient, come, white, black, &mut added[side]);
                }
            }
        }
        for side in 0..2 {
            if follows[side] {
                change_rows(
                    self.threats.get(),
                    &parent.threats[side],
                    &mut accumulator.threats[side],
                    removed[side].as_slice(),
                    added[side].as_slice(),
                );
            } else {
                self.sum_threats(side, accumulator);
            }
            let (king, block) = (kings[side], accumulator.board.block(side));
            if king != parent.board.king(side) || block != parent.board.block(side) {
                self.restart_piece_squares(side, accumulator, cache.as_deref_mut());
                continue;
            }
            let (mut removed, mut added) = (List::new(), List::new());
            let (before, after) = (&parent.board.squares, &accumulator.board.squares);
            let start = (block * BLOCK) as u32;
            for square in squares(changed) {
                let (old, new) = (before[square], after[square]);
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
                &parent.piece_squares[side],
                &mut accumulator.piece_squares[side],
                removed.as_slice(),
                added.as_slice(),
            );
        }
    }

    /// A first layer whose board is set, without a parent: every row of
    /// attacked squares, the threats and pairs summed, and the piece-square
    /// sums from the cache, if there is one.
    fn restart(&self, accumulator: &mut Accumulator, mut cache: Option<&mut RefreshCache>) {
        for square in 0..64 {
            accumulator.rows[square] = accumulator.board.row(square);
        }
        for side in 0..2 {
            self.sum_threats(side, accumulator);
            self.restart_piece_squares(side, accumulator, cache.as_deref_mut());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Accumulator, Network};
    use crate::guide::Error;

    #[test]
    fn a_mixed_accumulator_is_an_error() {
        let wrong = Accumulator {
            version: 0,
            ..Accumulator::default()
        };
        assert!(matches!(Network::same(&wrong), Err(Error::Mixed)));
    }
}
