//! The JSON-lines checker and its repetition guard.
//!
//! Provenance: adapted from provari `src/check.rs`; split here by plan 7, no
//! code re-copied. See `PROVENANCE.md`.
use std::collections::{HashMap, HashSet};
use std::time::Instant;

use shakmaty::{Color, KnownOutcome, Outcome, Position, uci::UciMove, variant::Atomic};

use crate::error::Rejection;
use crate::limits::{MOST_DEPTH, within};
use crate::rules::{Place, fen, legal, place};

pub(crate) struct Checker {
    pub(crate) attacker: Color,
    /// Every place met, numbered.
    pub(crate) ids: HashMap<Place, u32>,
    pub(crate) places: Vec<Place>,
    /// The proof's move in each attacker position, by place and counter.
    pub(crate) moves: HashMap<(u32, u32), UciMove>,
    /// The attacker positions shown won, by place and counter.
    pub(crate) won: HashSet<(u32, u32)>,
    /// Every move the proof allows, between places; a line can repeat a
    /// position only through a cycle here.
    pub(crate) edges: Vec<Vec<u32>>,
    pub(crate) deadline: Option<Instant>,
    pub(crate) visits: u64,
    /// The attacker moves of the line being walked.
    pub(crate) depth: usize,
}

impl Checker {
    pub(crate) fn new(attacker: Color, deadline: Option<Instant>) -> Checker {
        Checker {
            attacker,
            ids: HashMap::new(),
            places: Vec::new(),
            moves: HashMap::new(),
            won: HashSet::new(),
            edges: Vec::new(),
            deadline,
            visits: 0,
            depth: 0,
        }
    }

    pub(crate) fn id(&mut self, pos: &Atomic) -> u32 {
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

    // The 50-move counter grows along a line until a capture or pawn move,
    // after which no earlier position returns, so keyed with the counter the
    // proof cannot loop and every position is checked once.
    pub(crate) fn attacker_to_move(&mut self, pos: &Atomic, id: u32) -> Result<(), Rejection> {
        let key = (id, pos.halfmoves());
        if self.won.contains(&key) {
            return Ok(());
        }
        within(&mut self.visits, self.deadline, self.places.len())?;
        let Some(&uci) = self.moves.get(&key) else {
            if self.wins_by_capture(pos) {
                self.won.insert(key);
                return Ok(());
            }
            return Err(Rejection::invalid(format!(
                "the proof has no move for {}",
                fen(pos)
            )));
        };
        let m = uci
            .to_move(pos)
            .map_err(|_| Rejection::invalid(format!("{uci} is not legal in {}", fen(pos))))?;
        let mut next = pos.clone();
        next.play_unchecked(m);
        self.depth += 1;
        if self.depth > MOST_DEPTH {
            return Err(Rejection::unchecked(format!(
                "cannot check: a line longer than {MOST_DEPTH} attacker moves"
            )));
        }
        self.defender_to_move(&next, id)?;
        self.depth -= 1;
        self.won.insert(key);
        Ok(())
    }

    pub(crate) fn defender_to_move(&mut self, pos: &Atomic, before: u32) -> Result<(), Rejection> {
        if self.ends(pos)? {
            return Ok(());
        }
        let id = self.id(pos);
        self.edges[before as usize].push(id);
        for reply in legal(pos) {
            let mut next = pos.clone();
            next.play_unchecked(reply);
            if !self.ends(&next)? {
                let next_id = self.id(&next);
                self.edges[id as usize].push(next_id);
                self.attacker_to_move(&next, next_id)?;
            }
        }
        Ok(())
    }

    /// Whether a capture wins at once, as one exploding the king does.
    #[inline(never)]
    pub(crate) fn wins_by_capture(&self, pos: &Atomic) -> bool {
        pos.legal_moves().iter().any(|m| {
            let mut next = pos.clone();
            next.play_unchecked(*m);
            m.is_capture()
                && next.outcome()
                    == Outcome::Known(KnownOutcome::Decisive {
                        winner: self.attacker,
                    })
        })
    }

    /// Whether the game is over, which must be with the attacker winning.
    #[inline(never)]
    pub(crate) fn ends(&self, pos: &Atomic) -> Result<bool, Rejection> {
        match pos.outcome() {
            Outcome::Known(KnownOutcome::Decisive { winner }) if winner == self.attacker => {
                Ok(true)
            }
            Outcome::Known(_) => Err(Rejection::invalid(format!(
                "the game ends without the attacker winning: {}",
                fen(pos)
            ))),
            Outcome::Unknown if pos.halfmoves() >= 100 => Err(Rejection::invalid(format!(
                "the 50-move limit is reached: {}",
                fen(pos)
            ))),
            Outcome::Unknown => Ok(false),
        }
    }

    /// Rejects a cycle among the places the proof reaches.
    pub(crate) fn check_repetitions(&self) -> Result<(), Rejection> {
        cycle(&self.places, &self.edges)
    }
}

/// Rejects a cycle among places linked by the moves a proof allows.
pub(crate) fn cycle(places: &[Place], edges: &[Vec<u32>]) -> Result<(), Rejection> {
    // Unvisited, on the walk, or done.
    let mut state = vec![0u8; places.len()];
    for start in 0..places.len() {
        if state[start] != 0 {
            continue;
        }
        state[start] = 1;
        let mut walk = vec![(start, 0)];
        while let Some((place, next)) = walk.last_mut() {
            let Some(&successor) = edges[*place].get(*next) else {
                state[*place] = 2;
                walk.pop();
                continue;
            };
            *next += 1;
            let successor = successor as usize;
            match state[successor] {
                0 => {
                    state[successor] = 1;
                    walk.push((successor, 0));
                }
                1 => {
                    let place = &places[successor];
                    return Err(Rejection::invalid(format!(
                        "a line can repeat the position {} {}",
                        place.board,
                        if place.turn == Color::White { 'w' } else { 'b' },
                    )));
                }
                _ => {}
            }
        }
    }
    Ok(())
}
