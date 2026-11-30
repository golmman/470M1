//! The walk of a compact proof: its places, the root and the attacker's
//! positions.
//!
//! Provenance: adapted from provari `src/check.rs`; split here by plan 7, no
//! code re-copied. See `PROVENANCE.md`.
use std::collections::{HashMap, HashSet};
use std::time::Instant;

use shakmaty::{Color, KnownOutcome, Move, Outcome, Position, variant::Atomic};

use crate::error::Rejection;
use crate::limits::{LAST, MOST_DEPTH, within};
use crate::rules::{Place, fen, legal, place};

mod prove;

/// How a game stands for the attacker.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Won,
    /// Over otherwise, or at the 50-move limit.
    Failed,
    Open,
}

/// The walk of a compact proof (`docs/proof-format.md`): moves read where it
/// needs one, the defences generated, positions it can settle itself
/// settled, and each position's length worked out, with the counter up to
/// which its proof holds.
pub(crate) struct Walker<'a> {
    attacker: Color,
    moves: &'a [u32],
    pub(crate) next: usize,
    /// Each place proven, at the highest counter yet, with its length then
    /// and the counter up to which that proof holds.
    proven: HashMap<u32, (u32, u32, u32)>,
    /// Every place met, numbered, and the links of the proof's moves.
    ids: HashMap<Place, u32>,
    pub(crate) places: Vec<Place>,
    pub(crate) edges: Vec<Vec<u32>>,
    /// The places of the line being walked, and its attacker moves.
    line: HashSet<u32>,
    depth: usize,
    /// The attacker positions proven.
    pub(crate) won: usize,
    deadline: Option<Instant>,
    visits: u64,
}

impl Walker<'_> {
    pub(crate) fn new(attacker: Color, moves: &[u32], deadline: Option<Instant>) -> Walker<'_> {
        Walker {
            attacker,
            moves,
            next: 0,
            proven: HashMap::new(),
            ids: HashMap::new(),
            places: Vec::new(),
            edges: Vec::new(),
            line: HashSet::new(),
            depth: 0,
            won: 0,
            deadline,
            visits: 0,
        }
    }

    fn id(&mut self, pos: &Atomic) -> u32 {
        let place = place(pos);
        if let Some(&id) = self.ids.get(&place) {
            return id;
        }
        let id = self.places.len() as u32;
        self.ids.insert(place.clone(), id);
        self.places.push(place);
        self.edges.push(Vec::new());
        id
    }

    /// How the game stands, as shakmaty's `outcome` has it but from the side
    /// to move's legal moves, generated once, and the 50-move limit.
    fn judge(&self, pos: &Atomic, legal: &[Move]) -> State {
        match pos.variant_outcome() {
            Outcome::Known(KnownOutcome::Decisive { winner }) => {
                return if winner == self.attacker {
                    State::Won
                } else {
                    State::Failed
                };
            }
            Outcome::Known(_) => return State::Failed,
            Outcome::Unknown => {}
        }
        if legal.is_empty() {
            return if pos.is_check() && pos.turn() != self.attacker {
                State::Won
            } else {
                State::Failed
            };
        }
        if pos.is_insufficient_material() || pos.halfmoves() >= 100 {
            return State::Failed;
        }
        State::Open
    }

    /// Whether the attacker's move just played won at once: the defender's
    /// king exploded, which only a capture does, or the defender mated,
    /// which only a check does.
    #[inline(never)]
    fn won_at_once(next: &Atomic, capture: bool, check: bool) -> bool {
        (capture && next.is_variant_end()) || (check && next.legal_moves().is_empty())
    }

    /// The root's length, and the counter up to which it may go with the
    /// proof still holding.
    pub(crate) fn root(&mut self, root: &Atomic) -> Result<(u32, u32), Rejection> {
        let legal = legal(root);
        match self.judge(root, &legal) {
            State::Won => Ok((0, LAST)),
            State::Failed => Err(Rejection::invalid(format!(
                "the root is over or at the 50-move limit: {}",
                fen(root)
            ))),
            State::Open => {
                let id = self.id(root);
                if root.turn() == self.attacker {
                    self.attacker_to_move(root, id, legal)
                } else {
                    self.defender_to_move(root, id)
                }
            }
        }
    }

    /// Proves an attacker position, or finds it proven at a counter at
    /// least its own, and returns its length and the counter up to which
    /// its proof holds.
    fn attacker_to_move(
        &mut self,
        pos: &Atomic,
        id: u32,
        legal: Vec<Move>,
    ) -> Result<(u32, u32), Rejection> {
        let counter = pos.halfmoves();
        if let Some(&(highest, length, holds)) = self.proven.get(&id)
            && counter <= highest
        {
            return Ok((length, holds));
        }
        within(&mut self.visits, self.deadline, self.places.len())?;
        if !self.line.insert(id) {
            return Err(Rejection::invalid(format!("a line repeats {}", fen(pos))));
        }
        self.depth += 1;
        if self.depth > MOST_DEPTH {
            return Err(Rejection::unchecked(format!(
                "cannot check: a line longer than {MOST_DEPTH} attacker moves"
            )));
        }
        let (length, holds) = self.prove(pos, id, legal)?;
        self.depth -= 1;
        self.line.remove(&id);
        self.won += 1;
        let proven = self.proven.entry(id).or_insert((counter, length, holds));
        if counter > proven.0 {
            *proven = (counter, length, holds);
        }
        Ok((length, holds))
    }
}
