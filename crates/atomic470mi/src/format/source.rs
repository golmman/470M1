//! Where a walk's winning moves come from, and the two concrete choosers the
//! walk uses: the search's proof table and a proof file's indices.
//!
//! Provenance: adapted from provari `src/format.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use crate::board::{Move, Position};

use super::Error;
use super::walk::Chooser;

/// Where a walk's winning moves come from: the search's proof table through
/// a closure, a table-backed source, or (with `proof-db`) a store. Every
/// implementation returns the move the walk must play in an attacker position,
/// or `None` when it has none; the walk checks legality and the format's order.
pub trait ProofSource {
    /// The winning move for an attacker position, if one is recorded.
    fn winning_move(&mut self, pos: &Position) -> Option<Move>;
}

/// A closure over the search's proofs is a source.
impl<F: FnMut(&Position) -> Option<Move>> ProofSource for F {
    fn winning_move(&mut self, pos: &Position) -> Option<Move> {
        (self)(pos)
    }
}

/// A closure, wrapped so that it is a `ProofSource` by a concrete impl: Rust
/// cannot infer a closure's signature through the blanket impl above, so the
/// closure-taking `walk`/`encode` keep their call sites and hand the walk this
/// wrapper. A store calls `walk_source`/`encode_source` directly.
pub(super) struct Closure<F>(pub(super) F);

impl<F: FnMut(&Position) -> Option<Move>> ProofSource for Closure<F> {
    fn winning_move(&mut self, pos: &Position) -> Option<Move> {
        (self.0)(pos)
    }
}

/// The source's moves, written as their indices.
pub(super) struct FromSearch<S: ProofSource> {
    pub(super) source: S,
    pub(super) indices: Vec<u32>,
}

impl<S: ProofSource> Chooser for FromSearch<S> {
    fn choose(&mut self, pos: &Position, moves: &[Move]) -> Result<usize, Error> {
        let m = self
            .source
            .winning_move(pos)
            .ok_or_else(|| Error::Walk(format!("no winning move recorded for {}", pos.to_fen())))?;
        let index = moves.iter().position(|legal| *legal == m).ok_or_else(|| {
            Error::Move(format!(
                "the recorded move is not legal in {}",
                pos.to_fen()
            ))
        })?;
        self.indices.push(index as u32);
        Ok(index)
    }
}

/// A file's moves, read in order.
pub(super) struct FromFile<'a> {
    pub(super) indices: &'a [u32],
    pub(super) next: usize,
}

impl Chooser for FromFile<'_> {
    fn choose(&mut self, pos: &Position, moves: &[Move]) -> Result<usize, Error> {
        let index = *self
            .indices
            .get(self.next)
            .ok_or_else(|| Error::Move("the proof's moves run out".to_owned()))?
            as usize;
        self.next += 1;
        if index >= moves.len() {
            return Err(Error::Move(format!(
                "move {index} of {} in {}",
                moves.len(),
                pos.to_fen()
            )));
        }
        Ok(index)
    }
}
