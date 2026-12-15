//! The `prove --db` session: opens the store through one coordinator, passes
//! accepted proofs to it, answers warm lookups from the immutable loaded
//! snapshot, and reports the counters for the result.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use atomic_470m1::board::Move;
use atomic_470m1::proofs::{Proof, ProofSink};
use atomic_470m1::store::{Coordinator, Fact, Opened, Snapshot};

use crate::app::error::Error;

type FactId = (u64, u32, u32, u16);

/// A proof database session for one `prove` run.
pub(super) struct Db {
    inner: Arc<Inner>,
    path: PathBuf,
    entries_loaded: u64,
    compacted: bool,
    ignored_tail_bytes: u64,
}

/// What draining the coordinator returned.
pub(super) struct Drained {
    entries_added: u64,
}

/// The per-run counters, in the result's order.
pub(super) struct DbCounts {
    path: String,
    entries_loaded: u64,
    entries_added: u64,
    entries_used: u64,
    lookups: u64,
    hits: u64,
    root_lookups: u64,
    root_hits: u64,
    inner_lookups: u64,
    inner_hits: u64,
    ignored_tail_bytes: u64,
    compacted: bool,
}

impl DbCounts {
    pub(super) fn to_json(&self) -> Value {
        json!({
            "path": self.path,
            "entries_loaded": self.entries_loaded,
            "entries_added": self.entries_added,
            "entries_used": self.entries_used,
            "lookups": self.lookups,
            "hits": self.hits,
            "root_lookups": self.root_lookups,
            "root_hits": self.root_hits,
            "inner_lookups": self.inner_lookups,
            "inner_hits": self.inner_hits,
            "ignored_tail_bytes": self.ignored_tail_bytes,
            "compacted": self.compacted,
        })
    }
}

struct Inner {
    coordinator: Mutex<Option<Coordinator>>,
    failed: Arc<AtomicBool>,
    snapshot: Option<Snapshot>,
    root_lookups: AtomicU64,
    root_hits: AtomicU64,
    inner_lookups: AtomicU64,
    inner_hits: AtomicU64,
    used: Mutex<HashSet<FactId>>,
}

impl Inner {
    fn record_used(&self, key: u64, fact: &Fact) {
        let id = (key, fact.length, fact.limit, fact.m.map_or(0, Move::bits));
        lock(&self.used).insert(id);
    }

    fn warm(&self, hash: u64, counter: u32) -> Option<Proof> {
        let snapshot = self.snapshot.as_ref()?;
        self.inner_lookups.fetch_add(1, Ordering::Relaxed);
        let fact = snapshot.get(hash, counter)?;
        self.inner_hits.fetch_add(1, Ordering::Relaxed);
        self.record_used(hash, &fact);
        Some(Proof {
            m: fact.m,
            length: fact.length,
            limit: fact.limit,
        })
    }
}

/// The handle the search holds: accepted proofs go to the coordinator, warm
/// misses read the snapshot, and a failed writer stops the search.
#[derive(Clone)]
pub(super) struct Sink {
    inner: Arc<Inner>,
}

impl ProofSink for Sink {
    fn accept(&self, hash: u64, proof: Proof) {
        let guard = lock(&self.inner.coordinator);
        if let Some(coordinator) = guard.as_ref() {
            coordinator.add(
                hash,
                Fact {
                    m: proof.m,
                    length: proof.length,
                    limit: proof.limit,
                },
            );
        }
    }

    fn warm(&self, hash: u64, counter: u32) -> Option<Proof> {
        self.inner.warm(hash, counter)
    }

    fn stopped(&self) -> bool {
        self.inner.failed.load(Ordering::Acquire)
    }
}

impl Db {
    /// Opens and validates the database, compacts it when due, and snapshots
    /// the loaded live facts.
    pub(super) fn open(path: &Path) -> Result<Db, Error> {
        let Opened {
            coordinator,
            snapshot,
            entries_loaded,
            compacted,
            ignored_tail_bytes,
        } = Coordinator::open(path).map_err(Error::Store)?;
        let failed = coordinator.failed_flag();
        let snapshot = if snapshot.is_empty() {
            None
        } else {
            Some(snapshot)
        };
        Ok(Db {
            inner: Arc::new(Inner {
                coordinator: Mutex::new(Some(coordinator)),
                failed,
                snapshot,
                root_lookups: AtomicU64::new(0),
                root_hits: AtomicU64::new(0),
                inner_lookups: AtomicU64::new(0),
                inner_hits: AtomicU64::new(0),
                used: Mutex::new(HashSet::new()),
            }),
            path: path.to_path_buf(),
            entries_loaded,
            compacted,
            ignored_tail_bytes,
        })
    }

    /// The sink handle handed to the search.
    pub(super) fn sink(&self) -> Sink {
        Sink {
            inner: Arc::clone(&self.inner),
        }
    }

    /// The explicit root-key lookup before search, counted in `root_*`.
    pub(super) fn root_lookup(&self, hash: u64, counter: u32) {
        self.inner.root_lookups.fetch_add(1, Ordering::Relaxed);
        let Some(snapshot) = self.inner.snapshot.as_ref() else {
            return;
        };
        let Some(fact) = snapshot.get(hash, counter) else {
            return;
        };
        self.inner.root_hits.fetch_add(1, Ordering::Relaxed);
        self.inner.record_used(hash, &fact);
    }

    /// Drains/flushes the coordinator before the root proof is encoded or
    /// the result is printed; a failed commit returns the typed store error.
    pub(super) fn drain(&self) -> Result<Drained, Error> {
        let coordinator = lock(&self.inner.coordinator).take();
        let Some(coordinator) = coordinator else {
            return Err(Error::Store(atomic_470m1::store::Error::Worker {
                path: self.path.clone(),
            }));
        };
        let report = coordinator.finish();
        if let Some(error) = report.error {
            return Err(Error::Store(error));
        }
        Ok(Drained {
            entries_added: report.entries_added,
        })
    }

    /// The final counters, after the search and any proof export lookups.
    pub(super) fn counts(&self, drained: Drained) -> DbCounts {
        let root_lookups = self.inner.root_lookups.load(Ordering::Relaxed);
        let root_hits = self.inner.root_hits.load(Ordering::Relaxed);
        let inner_lookups = self.inner.inner_lookups.load(Ordering::Relaxed);
        let inner_hits = self.inner.inner_hits.load(Ordering::Relaxed);
        DbCounts {
            path: self.path.display().to_string(),
            entries_loaded: self.entries_loaded,
            entries_added: drained.entries_added,
            entries_used: lock(&self.inner.used).len() as u64,
            lookups: root_lookups.saturating_add(inner_lookups),
            hits: root_hits.saturating_add(inner_hits),
            root_lookups,
            root_hits,
            inner_lookups,
            inner_hits,
            ignored_tail_bytes: self.ignored_tail_bytes,
            compacted: self.compacted,
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
