//! Positions and the checker's move generation, all from shakmaty.
//!
//! Provenance: adapted from provari `src/check.rs`; split here by plan 7, no
//! code re-copied. See `PROVENANCE.md`.
use shakmaty::{
    Bitboard, Board, CastlingMode, Color, EnPassantMode, Move, Position, PositionError, Square,
    fen::Fen, variant::Atomic,
};

use crate::error::Rejection;

/// A position from its FEN, read as the prover reads one: as Lichess does,
/// castling rights and an en passant square the position cannot have are
/// dropped, and more material than a game can reach is let be.
pub(crate) fn parse(fen: &str) -> Result<Atomic, Rejection> {
    let setup: Fen = fen
        .parse()
        .map_err(|error| Rejection::invalid(format!("a bad FEN {fen}: {error}")))?;
    setup
        .into_position(CastlingMode::Standard)
        .or_else(PositionError::ignore_invalid_castling_rights)
        .or_else(PositionError::ignore_invalid_ep_square)
        .or_else(PositionError::ignore_too_much_material)
        .map_err(|error| Rejection::invalid(format!("an illegal position {fen}: {error}")))
}

pub(crate) fn fen(pos: &Atomic) -> String {
    Fen::from_position(pos, EnPassantMode::Legal).to_string()
}

/// The side to move's legal moves, on the heap. Generated here, out of
/// line, the walks' frames do not hold shakmaty's lists of 256 moves.
#[inline(never)]
pub(crate) fn legal(pos: &Atomic) -> Vec<Move> {
    pos.legal_moves().into_iter().collect()
}

pub(crate) fn place(pos: &Atomic) -> Place {
    Place {
        board: pos.board().clone(),
        turn: pos.turn(),
        castling: pos.castles().castling_rights(),
        ep: pos.legal_ep_square(),
    }
}

/// A position without its 50-move counter, which is what repeats: the en
/// passant square counts only when taking there is legal.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct Place {
    pub(crate) board: Board,
    pub(crate) turn: Color,
    pub(crate) castling: Bitboard,
    pub(crate) ep: Option<Square>,
}
