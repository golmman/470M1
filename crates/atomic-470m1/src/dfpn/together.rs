//! Searching together: the threads `solve` spawns over one store, their
//! shared counters and stop flag, and the changes one makes alone.
//!
//! Provenance: adapted from provari `v0.5.0` (`src/dfpn.rs`: `search_together`,
//! `search_root`, `flush`, `refresh`, `crowded`, `tick_together` and the
//! `*_alone` changes); see `PROVENANCE.md`.

use super::*;
use store::{Part, lock};

/// How far apart the threads' seeds sit: a helper's is the root search's
/// plus its number times this spread.
pub(super) const SEED_SPREAD: u64 = 0xD1B5_4A32_D192_ED03;
/// The busy marks' size as a power of two, one slot per top bits of a hash.
pub(super) const BUSY_BITS: u32 = 18;
/// Each busy thread's share of a number's growth (`crowd`), in percent.
pub(super) const SPREAD: u64 = 1;
/// The nodes a thread descends before it re-reads its open children.
pub(super) const REFRESH_AFTER: u64 = 16;
/// A helper thread's stack: the descent recurses without a depth bound.
const STACK: usize = 256 << 20;

impl<G: Guide + Send, O: Observer, S: ProofSink + Clone> Dfpn<G, O, S> {
    /// Searches the root with the other threads until one settles it or they
    /// stop; the numbers are the settler's, else this thread's.
    pub(super) fn search_together(&mut self, root: &Position) -> Numbers {
        let store = Arc::clone(&self.store);
        store.nodes.store(self.nodes, Relaxed);
        store.evals.store(self.evals, Relaxed);
        store.expansions.store(self.expansions, Relaxed);
        store.stop.store(false, Relaxed);
        *lock(&store.settled) = None;
        self.flushed_nodes = self.nodes;
        self.flushed_evals = self.evals;
        self.flushed_expansions = self.expansions;
        self.puts = 0;
        let numbers = std::thread::scope(|scope| {
            let mut helpers = Vec::new();
            for k in 1..store.threads {
                let part = Part::new(&store);
                let mut helper = self.helper(k);
                // A thread that cannot start drops its part: the others
                // search without it.
                let started =
                    std::thread::Builder::new()
                        .stack_size(STACK)
                        .spawn_scoped(scope, move || {
                            let _part = part;
                            helper.search_root(root);
                        });
                helpers.extend(started.ok());
            }
            let numbers = {
                let _part = Part::new(&store);
                self.search_root(root)
            };
            // Joined: the scope's end does not wait for a panic.
            for helper in helpers {
                if let Err(panic) = helper.join() {
                    std::panic::resume_unwind(panic);
                }
            }
            numbers
        });
        self.nodes = store.nodes.load(Relaxed);
        self.evals = store.evals.load(Relaxed);
        self.expansions = store.expansions.load(Relaxed);
        self.full = store.full.load(Relaxed);
        let settled = lock(&store.settled).take();
        // A settled root is not a spent budget: clear a stop another
        // thread's flag may have set here. Nothing settled counts as
        // stopped, as a search alone would.
        if settled.is_some() {
            if !store.full.load(Relaxed) {
                self.budget.resume();
            }
        } else {
            self.budget.stop();
        }
        settled.unwrap_or(numbers)
    }

    /// A helper's search: the same store, attacker, deadline and limits,
    /// fresh state of its own, a seed `k` spreads away and no observer.
    pub(super) fn helper(&self, k: usize) -> Dfpn<G, Noop, S> {
        let seed = self.seed.wrapping_add(SEED_SPREAD.wrapping_mul(k as u64));
        let mut guide = self.guide.helper();
        guide.set_seed(seed);
        Dfpn {
            attacker: self.attacker,
            guide,
            sink: self.sink.clone(),
            store: Arc::clone(&self.store),
            path: Vec::new(),
            attack_history: vec![0; 7 * 64],
            defense_history: vec![0; 7 * 64],
            buffers: Vec::new(),
            scratch: Vec::new(),
            line: Vec::new(),
            repetitions: [0; 16],
            budget: self.budget.clone(),
            full: false,
            seed,
            started: self.started,
            next_progress: self.next_progress,
            progress_every: self.progress_every,
            external_stop: self.external_stop.clone(),
            interrupted: false,
            live_root: None,
            iteration: self.iteration,
            observer: Noop,
            root_attacking: self.root_attacking,
            nodes: 0,
            evals: 0,
            expansions: 0,
            root_numbers: None,
            together: true,
            flushed_nodes: 0,
            flushed_evals: 0,
            flushed_expansions: 0,
            puts: 0,
            resumable: false,
            resumable_started: false,
            paused: false,
            checkpoint_every: None,
            next_checkpoint: self.next_checkpoint,
            frames: Vec::new(),
        }
    }
}

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// One thread's search of the root among others: once it settles the
    /// root, the others stop.
    fn search_root(&mut self, root: &Position) -> Numbers {
        let numbers = self.mid(root, INFINITY, INFINITY).numbers;
        self.flush();
        if numbers.proof == 0 || numbers.disproof == 0 {
            lock(&self.store.settled).get_or_insert(numbers);
            self.store.stop.store(true, Relaxed);
        }
        numbers
    }

    /// Together: adds this thread's counters since it last did to the
    /// store's and its entries to the table's count, and returns every
    /// thread's nodes and child evaluations.
    fn flush(&mut self) -> (u64, u64) {
        let nodes = self.nodes - self.flushed_nodes;
        let evals = self.evals - self.flushed_evals;
        let expansions = self.expansions - self.flushed_expansions;
        self.flushed_nodes = self.nodes;
        self.flushed_evals = self.evals;
        self.flushed_expansions = self.expansions;
        let puts = std::mem::take(&mut self.puts);
        self.table().count(puts);
        let store = &*self.store;
        let nodes = store.nodes.fetch_add(nodes, Relaxed) + nodes;
        let evals = store.evals.fetch_add(evals, Relaxed) + evals;
        store.expansions.fetch_add(expansions, Relaxed);
        (nodes, evals)
    }

    /// `tick` for a thread among others: it waits while another changes the
    /// store alone, and every 1,024 nodes adds its counters to the store's,
    /// stops every thread at the budget, the deadline or a full store, stops
    /// itself once another has, and rebuilds a stale filter or drops a dense
    /// one.
    pub(super) fn tick_together(&mut self) {
        self.store.pause.check();
        // By the nodes since the last flush, not a multiple of 1,024, which
        // the nodes that simulations count between ticks can step over.
        if self.nodes - self.flushed_nodes < 1024 {
            return;
        }
        let (nodes, evals) = self.flush();
        let now = Instant::now();
        self.guide.wall_tick(now.duration_since(self.started));
        let store = &*self.store;
        let reached = self.budget.reached(nodes, evals);
        let passed = self.budget.passed(now);
        let full = store.full.load(Relaxed);
        let external = self.external_stop_requested();
        if reached || passed || full || external {
            store.stop.store(true, Relaxed);
        }
        if external && !reached && !passed && !full {
            self.interrupted = true;
        }
        if store.stop.load(Relaxed) {
            self.budget.stop();
        }
        if store.table.filter_is_stale() || store.table.filter_is_dense() {
            self.change_filter_alone();
        }
        if now >= self.next_progress {
            self.next_progress = now + self.progress_every;
            if self.observer.active() {
                let progress = self.progress(now, nodes, evals, store.expansions.load(Relaxed));
                self.observer.progress(&progress);
            }
        }
    }

    /// Together: rebuilds a stale filter or drops a dense one while the
    /// other threads wait, unless one did meanwhile.
    #[cold]
    pub(super) fn change_filter_alone(&self) {
        let store = &*self.store;
        store.pause.alone(|| {
            if store.table.filter_is_stale() {
                store
                    .table
                    .rebuild_filter(store.proofs.keys(), store.proofs.taken());
            } else if store.table.filter_is_dense() {
                store.table.drop_filter();
            }
        });
    }

    /// Together: `drop_mates` while the other threads wait, unless one did
    /// meanwhile.
    #[cold]
    pub(super) fn drop_mates_alone(&mut self) {
        let store = &*self.store;
        store.pause.alone(|| {
            if store.mates_kept.load(Relaxed) {
                store.mates_kept.store(false, Relaxed);
                store.proofs.drop_mates();
            }
        });
    }
}
