//! Solving: the search's `solve` entry and `shorten`'s passes.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, `solve` and
//! `shorten`); see `PROVENANCE.md`.

use super::*;

impl<G: Guide + Send, O: Observer, S: ProofSink + Clone> Dfpn<G, O, S> {
    /// How many attacker moves the proven win takes, if one is found in time.
    pub fn solve(&mut self, root: &Position) -> Option<u32> {
        // A new pass must not show the previous pass's root numbers.
        self.live_root = None;
        // The search settles a position that has ended before reaching it;
        // a root that has ended, such as a sampled defender position, is
        // settled here, for the attacker as set.
        match status(root, self.attacker) {
            Status::Won => {
                self.add_proof(root.hash(), Proof::FINISHED);
                self.root_numbers = Some((0, INFINITY));
                return Some(0);
            }
            Status::Over => {
                self.root_numbers = Some((INFINITY, 0));
                return None;
            }
            Status::Open => {}
        }
        self.root_attacking = root.turn() == self.attacker;
        let root = root.clone();
        let numbers = if self.together {
            self.search_together(&root)
        } else {
            self.mid(&root, INFINITY, INFINITY).numbers
        };
        self.root_numbers = Some((numbers.proof, numbers.disproof));
        // Once the proofs are full, a win may rest on a proof never kept.
        if numbers.proof != 0 || self.full {
            return None;
        }
        self.proof_at(root.hash(), root.halfmoves())
            .or_else(|| self.recomputed(&root))
            .map(|proof| proof.length)
    }

    /// After a win of `length`, searches again with a limit one below the
    /// last win's length, so that the tables and proofs carry over: a
    /// position with so many moves left is the same problem whatever the
    /// root's limit, and stored proofs count wherever they fit. Calls
    /// `improved` after each shorter win, with the search and its length.
    /// Stops when the budget ends, the proofs fill, or a pass settles that no
    /// shorter win exists.
    pub fn shorten(
        &mut self,
        root: &Position,
        mut length: u32,
        mut improved: impl FnMut(&Self, u32),
    ) -> Shortening {
        let mut passes = 0;
        while length > 1 {
            self.set_most(length - 1);
            passes += 1;
            self.iteration = Some(passes);
            match self.solve(root) {
                Some(shorter) => {
                    length = shorter;
                    improved(self, shorter);
                }
                None => {
                    let shortest = !self.budget.stopped()
                        && !self.full
                        && self.root_numbers.is_some_and(|(_, disproof)| disproof == 0);
                    return Shortening {
                        length,
                        passes,
                        shortest,
                    };
                }
            }
        }
        // No win is shorter than one move.
        Shortening {
            length,
            passes,
            shortest: true,
        }
    }
}

/// What `Dfpn::shorten` found: the shortest win's length, the passes it ran,
/// and whether that length is known to be the shortest, by the search's
/// rules.
pub struct Shortening {
    pub length: u32,
    pub passes: u32,
    pub shortest: bool,
}
