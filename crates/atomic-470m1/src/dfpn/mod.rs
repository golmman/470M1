//! Depth-first proof-number search (df-pn, Nagai 2002) for Atomic wins: the
//! search, its tables and its three seams.
//!
//! The tree, by responsibility: `solve` enters and `shorten` iterates; `mid`
//! is the descent; `expand` and `evaluate` score a position's moves into
//! children; `simulate` and `replay` replay proofs; `mates` settles them and
//! `record` keeps them; `memory` is the tables, `memo` the learned guide's
//! position-pure cache and `numbers` their arithmetic; `tick` is the clock;
//! `guide`, `budget` and, in `format`, `ProofSource` are the seams; `tests`
//! holds the contract tests. `store`, `together`, `spread` and `pause` are
//! the threaded-search machinery used only when `--threads` exceeds 1. `Dfpn`'s fields stay private
//! to this module, so every child module reaches them; a method or constant
//! stays private unless a sibling uses it, and then `pub(super)` stops at
//! `dfpn` and never widens the crate's surface.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`): tablebase,
//! network, provability-model, progress and sampling code removed; the hand
//! guide and the single-threaded search remain. This tree is the plan 5 split
//! of that one file. See `PROVENANCE.md`.
//!
//! Every position has a proof number, how many unsettled leaves must still be
//! won to win it, and a disproof number, how many must fail to refute it. The
//! search always descends into the child that looks cheapest to settle, within
//! thresholds that keep it depth-first, and uses the 1+ε trick against
//! thrashing. Explosions in one move, either way, are settled without a search,
//! and so are checks and double threats after which every defence lets the
//! king be exploded.
//! Forcing attacker moves start cheaper than quiet ones, so they are tried
//! first while the quiet ones stay available: a check starts at its number of
//! evasions that survive, and a threat to explode the king cheaper the more
//! ways it threatens, unless its piece is cheap to blow up, and a plain move
//! whose piece is cheap to blow up starts dearer than the others. Defences
//! unlikely to refute start harder to refute, and ties go to the moves that
//! proved or refuted most so far (the history heuristic). When a defence is
//! proven, its proof is replayed on the other defences (Kawano's simulation),
//! which proves those it also answers. So is a threat: when a defender
//! position not in check is first expanded, a win the attacker would have at
//! once if the defender passed is replayed on every defence, and only those
//! that parry it stay open.
//!
//! A position keeps its children's numbers while it is searched and updates
//! only the child it searched. Children are scored from their moves' effects;
//! a child position is built only to descend into it. The attacker's plain
//! moves, quiet ones that neither check nor threaten, wait together as one
//! child, scored only when the search first wants one of them (as
//! KomoringHeights delays expansions): most positions never want one. When
//! they are scored, the guide's evaluation of the position scales their
//! starting numbers together.
//!
//! Each expanded position is evaluated once, by a hand-crafted evaluation, or
//! not at all when no guide is asked for, and its prospects for the attacker,
//! as a step from behind to ahead, scale its new children's starting numbers
//! (EF-PN, Winands and Schadd): lines that look winnable start cheaper to
//! prove and harder to refute.
//!
//! Positions are keyed without the 50-move counter, so that move orders share
//! their work. A proof records its length in attacker moves and the highest
//! counter it holds at, and only a proof that is shorter or holds further
//! joins it, so lengths shrink along every line of a proof and none can repeat
//! a position. Proofs that come out the same whenever worked out again, such
//! as an explosion at once, are not kept. Repeating a position of the current
//! line, the 50-move limit, and stalemate count as draws. A refutation that
//! relies on a repetition applies only while the repeated position is on the
//! line, and one that relies on the 50-move limit only from the same counter
//! upward.

use std::cmp::Reverse;
use std::collections::TryReserveError;

use crate::clock::Instant;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use crate::board::{Effect, Move, Position};
use crate::moves::{self, Mover};
use crate::progress::{Noop, Observer, Progress};
use crate::proofs::{NoSink, Proof, ProofSink, Proofs};
use crate::search::Key;
use crate::table::{self, Known, Table};
use crate::types::{BitboardExt, Color, Role};
use crate::{Status, status};

mod budget;
pub mod checkpoint;
mod evaluate;
mod expand;
mod guide;
mod mates;
mod memo;
mod memory;
mod mid;
mod model_guide;
mod numbers;
mod pause;
mod record;
mod replay;
mod simulate;
mod solve;
mod spread;
mod store;
mod tick;
mod together;

use budget::Budget;
pub use checkpoint::{
    CheckpointInfo, CheckpointMeta, Error as CheckpointError, HeaderInfo, SolveOutcome,
};
pub use guide::{Guide, Hand, NoGuide};
pub use memo::MemoStats;
pub use memory::{AUTO_MEMO_MB, MemoryPlan, plan, proofs_needed, split};
pub use model_guide::ModelGuide;
pub use numbers::Child;
pub use solve::Shortening;
use store::Store;
use tick::PROGRESS_EVERY;

use numbers::{
    ANY_LINE, EVASIONS, HANGING, INFINITY, LOST, Numbers, QUIET, THREAT, UNLIKELY, Value,
    WEAK_THREAT, busy_slot, combine, crowd, scale, share, widen,
};

/// The highest 50-move counter at which the game goes on.
const LAST: u32 = 99;

pub struct Dfpn<G: Guide = Hand, O: Observer = Noop, S: ProofSink = NoSink> {
    attacker: Color,
    guide: G,
    /// Database hooks: accepted proofs go out, warm lookups come in.
    sink: S,
    /// What the threads share: the table, the proofs and the shared flags.
    /// The proofs keep the proven positions, in a fixed amount of memory. A
    /// proof that comes out the same whenever it is worked out again
    /// (`recomputed`) is not kept: the attacker exploding the king at once,
    /// the defender mated, or a defence after which every move lets the king
    /// be exploded. The search spots those whenever it scores the move
    /// leading there, and proofs leave out the explosions for the checkers
    /// to find. Once the proofs first fill, a mate in one is not kept either
    /// (`drop_mates`).
    store: Arc<Store>,
    path: Vec<u64>,
    /// How often each attacker move, by piece and destination, proved a
    /// position, and how often each defence refuted one.
    attack_history: Vec<u32>,
    defense_history: Vec<u32>,

    /// Each depth's children, kept between expansions to spare allocations.
    buffers: Vec<Vec<Child>>,
    /// The legal moves being scored, the expanded position's or its passed
    /// position's, with their effects and whether the filter may hold their
    /// children.
    scratch: Vec<(Move, Effect, bool)>,
    /// The line of a replay (`simulate`), kept between replays.
    line: Vec<u64>,
    /// One bit, by hash, for each position on the line that the moves being
    /// scored could repeat (`mark_repetitions`): a clear bit spares
    /// `repeated` its walk back along the line.
    repetitions: [u64; 16],
    /// When to stop: the deadline, the counters' limits and the stop flag.
    budget: Budget,
    /// The proofs filled their memory, which stopped the search.
    full: bool,
    /// The tie-break seed, spread over all bits; 0 for none.
    seed: u64,
    /// When the search started, for progress's elapsed time.
    started: Instant,
    /// The next wall tick that samples progress.
    next_progress: Instant,
    /// How often the wall tick samples progress.
    progress_every: std::time::Duration,
    /// An external stop latch checked only at the wall tick; absent is never.
    external_stop: Option<Arc<AtomicBool>>,
    /// Whether the external stop ended the search.
    interrupted: bool,
    /// The root's current numbers, from its latest combine; reset by `solve`.
    live_root: Option<(u32, u32)>,
    /// The pass `shorten` is running, for progress.
    iteration: Option<u32>,
    observer: O,
    /// Whether the attacker is to move at the root, which tells the line's
    /// attacker moves from its plies.
    root_attacking: bool,
    pub nodes: u64,
    /// Child evaluations, the deterministic mechanism counter.
    pub evals: u64,
    /// Expanded positions.
    pub expansions: u64,
    /// The root's proof and disproof numbers when the search last stopped.
    pub root_numbers: Option<(u32, u32)>,
    /// Whether other threads share the store.
    together: bool,
    /// This worker's counters at its last `flush` into the store's.
    flushed_nodes: u64,
    flushed_evals: u64,
    flushed_expansions: u64,
    /// Table entries written since the last `count`, together.
    puts: usize,
    /// Whether the checkpointable descent is active.
    resumable: bool,
    /// Whether the checkpointable descent has started its root.
    resumable_started: bool,
    /// Whether a wall tick asked the checkpointable descent to pause.
    paused: bool,
    /// Pause cadence while checkpointing, absent otherwise.
    checkpoint_every: Option<std::time::Duration>,
    /// The next wall tick that pauses for a checkpoint.
    next_checkpoint: Instant,
    /// Explicit descent frames used by the checkpointable descent.
    frames: Vec<checkpoint::Frame>,
}

/// A move's place in the history tables: its piece and destination.
fn history_index(pos: &Position, m: Move) -> usize {
    let role = pos.role_at(m.from()).map_or(0, |role| role as usize);
    role * 64 + m.to() as usize
}

impl<G: Guide, O: Observer> Dfpn<G, O, NoSink> {
    /// As `new`, unless the memory cannot be had.
    pub fn try_new(
        root: &Position,
        guide: G,
        deadline: Instant,
        (table_mb, proofs_mb): (usize, usize),
        observer: O,
    ) -> Result<Dfpn<G, O>, TryReserveError> {
        Self::try_with_threads(root, guide, deadline, (table_mb, proofs_mb), observer, 1)
    }

    /// `try_new` with `threads` threads sharing the store: more than one
    /// searches together, one keeps a search alone's every counter.
    pub fn try_with_threads(
        root: &Position,
        guide: G,
        deadline: Instant,
        (table_mb, proofs_mb): (usize, usize),
        observer: O,
        threads: usize,
    ) -> Result<Dfpn<G, O>, TryReserveError> {
        Self::try_with_sink(
            root,
            guide,
            deadline,
            (table_mb, proofs_mb),
            observer,
            threads,
            NoSink,
        )
    }
}

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// `try_with_threads` with a proof sink or warm source; the default
    /// constructors use `NoSink`.
    pub fn try_with_sink(
        root: &Position,
        guide: G,
        deadline: Instant,
        (table_mb, proofs_mb): (usize, usize),
        observer: O,
        threads: usize,
        sink: S,
    ) -> Result<Dfpn<G, O, S>, TryReserveError> {
        let started = Instant::now();
        Ok(Dfpn {
            attacker: root.turn(),
            guide,
            sink,
            store: Arc::new(Store::new((table_mb, proofs_mb), threads)?),
            path: Vec::new(),
            attack_history: vec![0; 7 * 64],
            defense_history: vec![0; 7 * 64],

            buffers: Vec::new(),
            scratch: Vec::new(),
            line: Vec::new(),
            repetitions: [0; 16],
            budget: Budget::new(deadline),
            full: false,
            seed: 0,
            started,
            next_progress: started + PROGRESS_EVERY,
            progress_every: PROGRESS_EVERY,
            external_stop: None,
            interrupted: false,
            live_root: None,
            iteration: None,
            observer,
            root_attacking: true,
            nodes: 0,
            evals: 0,
            expansions: 0,
            root_numbers: None,
            together: threads > 1,
            flushed_nodes: 0,
            flushed_evals: 0,
            flushed_expansions: 0,
            puts: 0,
            resumable: false,
            resumable_started: false,
            paused: false,
            checkpoint_every: None,
            next_checkpoint: started,
            frames: Vec::new(),
        })
    }

    /// The shared table.
    fn table(&self) -> &Table {
        &self.store.table
    }

    /// The shared proofs.
    fn proofs(&self) -> &Proofs {
        &self.store.proofs
    }

    /// Whether the proofs still keep mates in one (`drop_mates`).
    fn mates_kept(&self) -> bool {
        self.store.mates_kept.load(Relaxed)
    }

    /// Perturbs the search's tie-breaks: among children with equal deciding
    /// numbers and equal history, the seed picks one by a hash of its
    /// position. 0 leaves every tie as it was.
    pub fn set_seed(&mut self, seed: u64) {
        self.seed = seed.wrapping_mul(together::SEED_SPREAD);
        self.guide.set_seed(self.seed);
    }

    /// The winning move for an attacker position, for reading the proof back:
    /// once the proofs have dropped their mates in one, a mate in one found
    /// again.
    pub fn winning_move(&self, pos: &Position, key: &Key) -> Option<Move> {
        match self.proof_at(key.0, key.1) {
            Some(proof) => proof.m,
            None => self.dropped_mate(pos),
        }
    }

    /// Whether the search stopped because its proofs filled their memory.
    pub fn proofs_full(&self) -> bool {
        self.full
    }

    /// Sets the external stop latch, read only at the wall tick; absent (the
    /// default) never stops.
    pub fn set_stop(&mut self, stop: Arc<AtomicBool>) {
        self.external_stop = Some(stop);
    }

    /// Whether the external stop latch ended this search.
    pub fn interrupted(&self) -> bool {
        self.interrupted
    }

    /// Sets how often the wall tick samples progress; one second by default.
    pub fn set_progress_every(&mut self, every: std::time::Duration) {
        self.progress_every = every;
        self.next_progress = self.started + every;
    }

    /// Whether the external stop latch asks the search to stop.
    fn external_stop_requested(&self) -> bool {
        self.external_stop
            .as_ref()
            .is_some_and(|stop| stop.load(Relaxed))
    }

    /// The learned guide's memo counters, if it has a memo; output only.
    pub fn memo_stats(&self) -> Option<MemoStats> {
        self.guide.memo()
    }
}

#[cfg(test)]
mod tests;
