//! The `Store`: what the search's threads share — the table, the proofs, the
//! shared counters and flags, the pause and the busy marks — behind an `Arc`
//! so a worker reaches it from any thread. One thread keeps the same state,
//! paid for the same way: the counters stay on the worker.
//!
//! Provenance: adapted from provari `v0.5.0` (`src/dfpn.rs`'s `Store`, `Part`
//! and `busy`); see `PROVENANCE.md`.

use std::collections::TryReserveError;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::pause::Pause;
use super::{Numbers, together::BUSY_BITS};
use crate::proofs::{MAX_THREADS, Proofs};
use crate::table::Table;

pub(super) struct Store {
    pub(super) table: Table,
    /// The proven positions, in a fixed amount of memory. Once the proofs
    /// first fill, a mate in one is not kept either (`drop_mates`).
    pub(super) proofs: Proofs,
    /// Whether the proofs keep mates in one: until they first fill, when
    /// they drop them so that the search goes on.
    pub(super) mates_kept: AtomicBool,
    /// How many threads share the store.
    pub(super) threads: usize,
    /// The nodes over all workers, flushed now and then.
    pub(super) nodes: AtomicU64,
    /// The child evaluations over all workers, flushed with the nodes.
    pub(super) evals: AtomicU64,
    /// The expansions over all workers, flushed with the nodes.
    pub(super) expansions: AtomicU64,
    /// The search must stop, shared across threads.
    pub(super) stop: AtomicBool,
    /// The proofs filled their memory.
    pub(super) full: AtomicBool,
    /// The root's numbers as the thread that settled it left them.
    pub(super) settled: Mutex<Option<Numbers>>,
    /// Lets a thread drop the mates in one, or rebuild or drop the table's
    /// filter, while the others wait, as these move what they read.
    pub(super) pause: Pause,
    /// Together: how many threads search below each position, by its hash
    /// (`crowded`); empty for a search alone.
    pub(super) busy: Vec<AtomicU16>,
}

impl Store {
    /// A store for `threads` threads — shared when more than one — with
    /// `table_mb` for the table and `proofs_mb` for the proofs.
    pub(super) fn new(
        (table_mb, proofs_mb): (usize, usize),
        threads: usize,
    ) -> Result<Store, TryReserveError> {
        debug_assert!(threads <= MAX_THREADS, "the cyclic stretch locks assume it");
        let shared = threads > 1;
        Ok(Store {
            table: Table::new(table_mb, shared)?,
            proofs: Proofs::new(proofs_mb, shared)?,
            mates_kept: AtomicBool::new(true),
            threads,
            nodes: AtomicU64::new(0),
            evals: AtomicU64::new(0),
            expansions: AtomicU64::new(0),
            stop: AtomicBool::new(false),
            full: AtomicBool::new(false),
            settled: Mutex::new(None),
            pause: Pause::new(),
            busy: if shared {
                let mut busy = Vec::new();
                busy.try_reserve_exact(1 << BUSY_BITS)?;
                busy.resize_with(1 << BUSY_BITS, AtomicU16::default);
                busy
            } else {
                Vec::new()
            },
        })
    }
}

/// A thread's part in a search together, from before it starts: when it
/// ends, the pause no longer waits for it, and if it panicked, the others
/// stop too, and the search fails with it once they end.
pub(super) struct Part<'s>(&'s Store);

impl<'s> Part<'s> {
    pub(super) fn new(store: &'s Store) -> Part<'s> {
        store.pause.enter();
        Part(store)
    }
}

impl Drop for Part<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.stop.store(true, Relaxed);
        }
        self.0.pause.leave();
    }
}

/// A poison-tolerant lock: a thread that panics holding a shared mutex must
/// not stop the others.
pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
