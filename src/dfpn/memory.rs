//! The tables: keys and move limits, lookup and store, the filter and its
//! prefetch, `settle`, and the `--memory` split between table and proofs.
//!
//! A search may be limited to wins in at most so many attacker moves. Proofs
//! know their lengths, so one counts wherever it fits the moves left; the table
//! keeps what it learns apart for each number of moves left, since a position
//! refuted for lack of moves may be won with more.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, table access and
//! the memory split); see `PROVENANCE.md`.

use super::*;

/// Where the table keeps a position's plain moves together.
pub(super) const GROUP: u64 = 0x2545_f491_4f6c_dd1d;

impl<G: Guide, O: Observer> Dfpn<G, O> {
    /// Remembers a finished game that is not won, as a refutation: a won one
    /// is the defender mated, which `recomputed` finds again.
    pub(super) fn settle(&mut self, hash: u64, counter: u32, value: Value, work: u64) -> Value {
        if value.numbers.proof != 0 {
            self.store(hash, counter, value, work);
        }
        value
    }

    /// The attacker moves left `depth` plies from the root.
    pub(super) fn remaining(&self, depth: usize) -> u32 {
        match self.budget.most() {
            None => u32::MAX,
            Some(most) => {
                let made = (depth + usize::from(self.root_attacking)) / 2;
                most.saturating_sub(u32::try_from(made).unwrap_or(u32::MAX))
            }
        }
    }

    /// A position's key in the table with `remaining` attacker moves left:
    /// its hash, apart for each number of moves left under a limit.
    pub(super) fn key(&self, hash: u64, remaining: u32) -> u64 {
        match self.budget.most() {
            None => hash,
            Some(_) => hash ^ (u64::from(remaining) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        }
    }

    /// Whether the proofs or the table may hold a child: its hash for the
    /// proofs, its key for the table.
    pub(super) fn seen(&self, hash: u64, key: u64) -> bool {
        self.table.may_hold(hash) || (key != hash && self.table.may_hold(key))
    }

    /// Starts loading what a child's scoring reads: its filter words while the
    /// filter is read, else its table cluster and proof slot at once.
    pub(super) fn prefetch_child(&self, hash: u64, remaining: u32, filtering: bool) {
        if filtering {
            self.prefetch_seen(hash, remaining);
        } else {
            self.table.prefetch(self.key(hash, remaining));
            self.proofs.prefetch(hash);
        }
    }

    /// Reads the filter's bit of every listed child, their words' loads under
    /// way, and starts the table reads of the children it may hold.
    pub(super) fn read_filter(&self, moves: &mut [(Move, Effect, bool)], remaining: u32) {
        for (_, effect, seen) in moves.iter_mut() {
            let key = self.key(effect.hash, remaining);
            *seen = self.seen(effect.hash, key);
            if *seen {
                self.table.prefetch(key);
                self.proofs.prefetch(effect.hash);
            }
        }
    }

    /// Starts loading the filter's words for a child: for its hash, and for
    /// its key under a limit on moves.
    pub(super) fn prefetch_seen(&self, hash: u64, remaining: u32) {
        self.table.prefetch_filter(hash);
        let key = self.key(hash, remaining);
        if key != hash {
            self.table.prefetch_filter(key);
        }
    }

    /// The shortest proof of a position that holds at this counter, if it
    /// takes at most `remaining` attacker moves.
    pub(super) fn proof_within(&self, hash: u64, counter: u32, remaining: u32) -> Option<Proof> {
        self.proof_at(hash, counter)
            .filter(|proof| proof.length <= remaining)
    }

    /// What the table knows about a position at this counter on this line: a
    /// mate in one only where `mates` finds that its move mates.
    pub(super) fn lookup(
        &self,
        hash: u64,
        counter: u32,
        mates: impl FnOnce(Move) -> bool,
    ) -> Option<Value> {
        match self.table.get(hash)? {
            Known::Mate(bits) => mates(Move::from_proof_bits(bits)).then_some(Value::WON),
            Known::Open { proof, disproof } => Some(Value::open(Numbers { proof, disproof })),
            Known::Refuted { cycle, from } => {
                if counter < from {
                    return None;
                }
                let cycle = match cycle {
                    None => ANY_LINE,
                    Some(repeated) => self
                        .path
                        .iter()
                        .position(|&on_line| table::check(on_line) == repeated)?
                        as u32,
                };
                Some(Value {
                    numbers: LOST,
                    cycle,
                    fifty: from > 0,
                })
            }
        }
    }

    /// Stores a value with the work that found it, which decides how long
    /// the table keeps it. Out of line, with the table's `put` in it: the
    /// other way round costs the search's loops more instructions.
    #[inline(never)]
    pub(super) fn store(&mut self, hash: u64, counter: u32, value: Value, work: u64) {
        let known = if value.numbers.disproof != 0 {
            Known::Open {
                proof: value.numbers.proof,
                disproof: value.numbers.disproof,
            }
        } else {
            Known::Refuted {
                cycle: (value.cycle != ANY_LINE)
                    .then(|| table::check(self.path[value.cycle as usize])),
                from: if value.fifty { counter } else { 0 },
            }
        };
        self.table.put(hash, known, work);
        self.refresh_filter();
    }

    /// Rebuilds the table's filter once it is stale.
    #[inline(always)]
    pub(super) fn refresh_filter(&mut self) {
        if self.table.filter_is_stale() {
            self.table
                .rebuild_filter(self.proofs.keys(), self.proofs.taken());
        }
    }

    /// The shortest proof of a position that holds at this counter.
    pub(super) fn proof_at(&self, hash: u64, counter: u32) -> Option<Proof> {
        if !self.table.may_hold(hash) {
            return None;
        }
        self.proofs.get(hash, counter)
    }
}

/// How `--memory` divides between the table and the proofs: the proofs get
/// what the search's budget needs (`proofs_needed`), up to three quarters,
/// and at least what is left after the table's largest power of two up to two
/// thirds; the table gets the rest. Proofs that fill stop a search, once their
/// mates in one are dropped, while a full table costs little. Each takes at
/// most `MOST_ONE` megabytes.
pub fn split(memory_mb: usize, needed_mb: usize) -> (usize, usize) {
    let table = match memory_mb.saturating_mul(2) / 3 {
        0 => 0,
        most => (1 << most.ilog2()).min(MOST_ONE),
    };
    let proofs = needed_mb
        .min(memory_mb - memory_mb / 4)
        .max(memory_mb - table)
        .min(MOST_ONE);
    ((memory_mb - proofs).min(MOST_ONE), proofs)
}

/// The proofs' megabytes a search's budget needs, the less of what its time
/// limit and its nodes need.
pub fn proofs_needed(seconds: Option<f64>, nodes: Option<u64>) -> usize {
    let for_time = seconds.map(|seconds| (seconds * PROOF_MB_A_SECOND).ceil() as usize);
    let for_nodes =
        nodes.map(|nodes| nodes.saturating_mul(PROOF_BYTES_A_NODE).div_ceil(1 << 20) as usize);
    match (for_nodes, for_time) {
        (Some(nodes), Some(time)) => nodes.min(time),
        (nodes, time) => nodes.or(time).unwrap_or(0),
    }
}

/// Proof memory a search may need for each second of its time limit and each
/// node of its budget, at 12 bytes a proof.
pub(super) const PROOF_MB_A_SECOND: f64 = 1.5;
pub(super) const PROOF_BYTES_A_NODE: u64 = 3;

/// The most megabytes one table may take: no allocation reaches `isize::MAX`
/// bytes, which on 32-bit targets such as WebAssembly is 2 GB.
pub(super) const MOST_ONE: usize = isize::MAX as usize >> 20;
