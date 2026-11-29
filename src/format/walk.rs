//! The write/read walk: the attacker's move each position needs, and the
//! proof's length and indices. This is the format's walk, not the
//! measure-only `crate::walk`.
//!
//! Provenance: adapted from provari `src/format.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use std::collections::{HashMap, HashSet};

use crate::board::{Move, Position};
use crate::types::Color;

use super::order::{State, is_capture, judge, number, won_at_once};
use super::source::{Closure, FromFile, FromSearch, ProofSource};
use super::{Error, Header, Strategy};

/// Where a walk's moves come from: the search's when writing, the file's
/// when reading. `choose` returns the index of the move in `moves`, the
/// position's legal moves in the format's order.
pub(super) trait Chooser {
    fn choose(&mut self, pos: &Position, moves: &[Move]) -> Result<usize, Error>;
}

struct Walk<C> {
    attacker: Color,
    chooser: C,
    /// Each position proven, by hash, at the highest counter yet, with its
    /// length then.
    proven: HashMap<u64, (u32, u32)>,
    /// The move of each position proven at its highest counter, if kept.
    strategy: Option<Strategy>,
    /// The positions of the line being walked, by hash: one met again ends
    /// the walk, as a proof cannot repeat a position.
    line: HashSet<u64>,
}

impl<C: Chooser> Walk<C> {
    fn root(&mut self, root: &Position) -> Result<u32, Error> {
        let legal = root.legal_moves();
        match judge(root, self.attacker, &legal) {
            State::Won => Ok(0),
            State::Failed => Err(Error::Walk(format!(
                "the root is over or at the 50-move limit: {}",
                root.to_fen()
            ))),
            State::Open if root.turn() == self.attacker => self.attacker_to_move(root, legal),
            State::Open => self.defender_to_move(root, legal),
        }
    }

    fn attacker_to_move(&mut self, pos: &Position, legal: Vec<Move>) -> Result<u32, Error> {
        let (hash, counter) = (pos.hash(), pos.halfmoves());
        if let Some(&(highest, length)) = self.proven.get(&hash)
            && counter <= highest
        {
            return Ok(length);
        }
        if !self.line.insert(hash) {
            return Err(Error::Walk(format!("a line repeats {}", pos.to_fen())));
        }
        let (length, m) = self.prove(pos, legal)?;
        self.line.remove(&hash);
        if self
            .proven
            .get(&hash)
            .is_none_or(|&(highest, _)| counter > highest)
        {
            self.proven.insert(hash, (counter, length));
            if let Some(strategy) = &mut self.strategy {
                strategy.insert(hash, m);
            }
        }
        Ok(length)
    }

    /// Proves an attacker position: its length, and its move.
    fn prove(&mut self, pos: &Position, legal: Vec<Move>) -> Result<(u32, Option<Move>), Error> {
        // Checks first, then the format's order, which tells every move
        // apart. The positions after the moves are made again where needed,
        // which costs less than keeping them all.
        let mut moves: Vec<(bool, u32, Move)> = Vec::with_capacity(legal.len());
        for &m in &legal {
            let next = pos.play(m);
            let check = next.in_check();
            if won_at_once(&next, self.attacker, is_capture(pos, m), check) {
                return Ok((1, Some(m)));
            }
            moves.push((!check, number(pos, m), m));
        }
        moves.sort_unstable_by_key(|&(quiet, number, _)| (quiet, number));
        for &(_, _, m) in moves.iter().take_while(|&&(quiet, ..)| !quiet) {
            if let Some(length) = self.wins_in_two(&pos.play(m)) {
                return Ok((length, Some(m)));
            }
        }
        let mut ordered = legal;
        ordered.clear();
        ordered.extend(moves.iter().map(|&(.., m)| m));
        let m = ordered[self.chooser.choose(pos, &ordered)?];
        let next = pos.play(m);
        let replies = next.legal_moves();
        Ok((1 + self.defender_to_move(&next, replies)?, Some(m)))
    }

    /// Whether a check leaves the defender lost at once whatever it does,
    /// and the length then.
    fn wins_in_two(&self, pos: &Position) -> Option<u32> {
        let replies = pos.legal_moves();
        if judge(pos, self.attacker, &replies) != State::Open {
            return None;
        }
        let mut longest = 0;
        for reply in replies {
            let next = pos.play(reply);
            let legal = next.legal_moves();
            if judge(&next, self.attacker, &legal) != State::Open {
                return None;
            }
            if !self.capture_wins(&next, &legal) {
                return None;
            }
            longest = 1;
        }
        Some(1 + longest)
    }

    fn capture_wins(&self, pos: &Position, legal: &[Move]) -> bool {
        legal.iter().any(|&m| {
            is_capture(pos, m) && {
                let next = pos.play(m);
                won_at_once(&next, self.attacker, true, next.in_check())
            }
        })
    }

    fn defender_to_move(&mut self, pos: &Position, mut replies: Vec<Move>) -> Result<u32, Error> {
        match judge(pos, self.attacker, &replies) {
            State::Won => return Ok(0),
            State::Failed => {
                return Err(Error::Walk(format!(
                    "the line ends without the attacker winning: {}",
                    pos.to_fen()
                )));
            }
            State::Open => {}
        }
        if !self.line.insert(pos.hash()) {
            return Err(Error::Walk(format!("a line repeats {}", pos.to_fen())));
        }
        // No two moves share a number.
        replies.sort_unstable_by_key(|&m| number(pos, m));
        let mut longest = 0;
        for reply in replies {
            let next = pos.play(reply);
            let legal = next.legal_moves();
            if judge(&next, self.attacker, &legal) != State::Open {
                return Err(Error::Walk(format!(
                    "a defence ends the line without the attacker winning: {}",
                    pos.to_fen()
                )));
            }
            longest = longest.max(self.attacker_to_move(&next, legal)?);
        }
        self.line.remove(&pos.hash());
        Ok(longest)
    }
}

/// Walks a proof of `attacker`'s win from `root`, whoever is to move there,
/// with the move `source` gives in each attacker position that needs one:
/// its header, length included, and its moves.
pub fn walk(
    root: &Position,
    attacker: Color,
    source: impl FnMut(&Position) -> Option<Move>,
) -> Result<(Header, Vec<u32>), Error> {
    walk_source(root, attacker, Closure(source))
}

/// `walk` for any proof source.
pub fn walk_source(
    root: &Position,
    attacker: Color,
    source: impl ProofSource,
) -> Result<(Header, Vec<u32>), Error> {
    let board = root.clone();
    let mut walk = Walk {
        attacker,
        chooser: FromSearch {
            source,
            indices: Vec::new(),
        },
        proven: HashMap::new(),
        strategy: None,
        line: HashSet::new(),
    };
    let length = walk.root(&board)?;
    let indices = walk.chooser.indices;
    let header = Header {
        root: root.to_fen(),
        attacker: (attacker != board.turn()).then_some(attacker),
        tablebases: 0,
        moves: length,
        positions: indices.len() as u64,
    };
    Ok((header, indices))
}

/// Walks a proof back into its root, its attacker, and the move of every
/// attacker position it proves: the moves written and those its settled
/// positions take.
pub fn strategy(header: &Header, indices: &[u32]) -> Result<(Position, Color, Strategy), Error> {
    if header.tablebases > 0 {
        return Err(Error::Tablebases(format!(
            "the proof needs the tablebases up to {} pieces",
            header.tablebases
        )));
    }
    let root = crate::position(&header.root)
        .map_err(|e| Error::Position(format!("an illegal root: {e}")))?;
    let board = root.clone();
    let attacker = match header.attacker {
        None => board.turn(),
        Some(attacker) if attacker != board.turn() => attacker,
        Some(_) => {
            return Err(Error::Header(
                "the header names the side to move as the attacker".to_owned(),
            ));
        }
    };
    let mut walk = Walk {
        attacker,
        chooser: FromFile { indices, next: 0 },
        proven: HashMap::new(),
        strategy: Some(Strategy::new()),
        line: HashSet::new(),
    };
    let length = walk.root(&board)?;
    if walk.chooser.next != indices.len() || length != header.moves {
        return Err(Error::Mismatch(
            "the proof does not match its header".to_owned(),
        ));
    }
    Ok((root, attacker, walk.strategy.unwrap_or_default()))
}
