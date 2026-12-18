//! The `prove --db` session: opens the store through one coordinator, passes
//! accepted proofs to it, answers warm lookups from the immutable loaded
//! snapshot, and reports the counters for the result.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use atomic_470m1::board::Move;
use atomic_470m1::proofs::{Proof, ProofSink};
use atomic_470m1::store::{
    BATCH_RECORDS, BATCH_WAIT, Coordinator, Fact, Live as StoreLive, Opened, Snapshot,
};

use crate::app::error::Error;
use atomic_470m1::dfpn::CheckpointError;

type FactId = (u64, u32, u32, u16);

/// A proof database session for one `prove` run.
pub(super) struct Db {
    inner: Arc<Inner>,
    path: PathBuf,
    entries_loaded: u64,
    compacted: bool,
    ignored_tail_bytes: u64,
    prefix_bytes: u64,
    prefix_entries: u64,
}

/// What draining the coordinator returned.
pub(super) struct Drained {
    entries_added: u64,
}

/// A lock-free view of the live database counters for progress lines.
#[derive(Clone)]
pub(super) struct Live {
    inner: Arc<Inner>,
}

/// The counters one progress sample reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Marks {
    pub facts_added: u64,
    pub entries: u64,
    pub bytes: u64,
}

impl Live {
    pub(super) fn marks(&self) -> Marks {
        Marks {
            facts_added: self.inner.facts_added.load(Ordering::Relaxed),
            entries: self.inner.committed.entries(),
            bytes: self.inner.committed.bytes(),
        }
    }
}

/// The per-run counters, in the result's order.
pub(super) struct DbCounts {
    path: String,
    entries_loaded: u64,
    entries_added: u64,
    facts_added: u64,
    entries: u64,
    bytes: u64,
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
            "facts_added": self.facts_added,
            "entries": self.entries,
            "bytes": self.bytes,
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
    pending: Mutex<Pending>,
    failed: Arc<AtomicBool>,
    committed: StoreLive,
    facts_added: AtomicU64,
    snapshot: Option<Snapshot>,
    root_lookups: AtomicU64,
    root_hits: AtomicU64,
    inner_lookups: AtomicU64,
    inner_hits: AtomicU64,
    used: Mutex<HashSet<FactId>>,
}

/// Accepted facts buffered on the search side before one channel send. The
/// buffer flushes at the writer's record limit or its wait after the first
/// fact, and `drain` always flushes the remainder before the result.
struct Pending {
    facts: Vec<(u64, Fact)>,
    first: Option<Instant>,
    records: usize,
    wait: Duration,
}

impl Pending {
    fn new(records: usize, wait: Duration) -> Pending {
        Pending {
            facts: Vec::with_capacity(records),
            first: None,
            records,
            wait,
        }
    }

    fn push(&mut self, now: Instant, key: u64, fact: Fact) -> bool {
        if self.first.is_none() {
            self.first = Some(now);
        }
        self.facts.push((key, fact));
        self.facts.len() >= self.records
            || self
                .first
                .is_some_and(|first| now.duration_since(first) >= self.wait)
    }

    fn take(&mut self) -> Vec<(u64, Fact)> {
        self.first = None;
        std::mem::replace(&mut self.facts, Vec::with_capacity(self.records))
    }

    fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }
}

impl Inner {
    /// Flushes the buffered facts to the writer; called with `pending`
    /// locked so drain cannot commit before a taken batch is queued.
    fn flush_locked(&self, pending: &mut Pending) {
        if pending.is_empty() {
            return;
        }
        let batch = pending.take();
        if let Some(coordinator) = lock(&self.coordinator).as_ref() {
            coordinator.add_batch(batch);
        }
    }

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
        let fact = Fact {
            m: proof.m,
            length: proof.length,
            limit: proof.limit,
        };
        self.inner.facts_added.fetch_add(1, Ordering::Relaxed);
        let mut pending = lock(&self.inner.pending);
        if pending.push(Instant::now(), hash, fact) {
            self.inner.flush_locked(&mut pending);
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
    /// the loaded live facts. With `resume_prefix` the run started from a
    /// checkpoint whose warm snapshot was exactly that committed prefix; the
    /// database is not compacted and extra facts beyond the prefix are
    /// ignored for warm lookups.
    pub(super) fn open_with(path: &Path, resume_prefix: Option<(u64, u64)>) -> Result<Db, Error> {
        let prefix_snapshot = match resume_prefix {
            Some((bytes, entries)) => {
                let snapshot =
                    atomic_470m1::store::Store::snapshot_prefix(path, bytes).map_err(|error| {
                        Error::Checkpoint(CheckpointError::DbPrefix {
                            needed_bytes: bytes,
                            have_bytes: std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0),
                            detail: error.to_string(),
                        })
                    })?;
                if snapshot.entries() != entries {
                    return Err(Error::Checkpoint(CheckpointError::DbPrefix {
                        needed_bytes: bytes,
                        have_bytes: std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0),
                        detail: format!(
                            "the prefix holds {} live facts, the checkpoint recorded {entries}",
                            snapshot.entries()
                        ),
                    }));
                }
                Some(snapshot)
            }
            None => None,
        };
        let opened = if resume_prefix.is_some() {
            Coordinator::open_resume(path)
        } else {
            Coordinator::open(path)
        }
        .map_err(Error::Store)?;
        let Opened {
            coordinator,
            snapshot,
            entries_loaded,
            compacted,
            ignored_tail_bytes,
            valid_bytes,
        } = opened;
        let (prefix_bytes, prefix_entries) = match resume_prefix {
            Some(prefix) => prefix,
            None => (valid_bytes, entries_loaded),
        };
        let snapshot = prefix_snapshot.unwrap_or(snapshot);
        let failed = coordinator.failed_flag();
        let committed = coordinator.live();
        let snapshot = if snapshot.is_empty() {
            None
        } else {
            Some(snapshot)
        };
        Ok(Db {
            inner: Arc::new(Inner {
                coordinator: Mutex::new(Some(coordinator)),
                pending: Mutex::new(Pending::new(BATCH_RECORDS, BATCH_WAIT)),
                failed,
                committed,
                facts_added: AtomicU64::new(0),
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
            prefix_bytes,
            prefix_entries,
        })
    }

    /// The committed database prefix this run's warm snapshot came from.
    pub(super) fn prefix(&self) -> (u64, u64) {
        (self.prefix_bytes, self.prefix_entries)
    }

    /// The sink handle handed to the search.
    pub(super) fn sink(&self) -> Sink {
        Sink {
            inner: Arc::clone(&self.inner),
        }
    }

    /// The lock-free live counters the observer reads at wall ticks.
    pub(super) fn live(&self) -> Live {
        Live {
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
        {
            let mut pending = lock(&self.inner.pending);
            self.inner.flush_locked(&mut pending);
        }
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
            facts_added: self.inner.facts_added.load(Ordering::Relaxed),
            entries: self.inner.committed.entries(),
            bytes: self.inner.committed.bytes(),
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

#[cfg(test)]
mod tests {
    use super::Pending;
    use std::time::{Duration, Instant};

    #[test]
    fn pending_batches_at_the_record_limit_or_after_the_wait() {
        let start = Instant::now();
        let fact = atomic_470m1::store::Fact {
            m: None,
            length: 1,
            limit: 99,
        };
        let mut limit = Pending::new(2, Duration::from_secs(100));
        assert!(!limit.push(start, 1, fact));
        assert!(limit.push(start + Duration::from_millis(1), 2, fact));
        assert_eq!(limit.take().len(), 2);
        assert!(limit.is_empty());

        let mut timed = Pending::new(10, Duration::from_millis(100));
        assert!(!timed.push(start + Duration::from_secs(1), 3, fact));
        assert!(!timed.push(start + Duration::from_millis(1099), 4, fact));
        assert!(timed.push(start + Duration::from_millis(1100), 5, fact));
        assert_eq!(timed.take().len(), 3);
        assert!(timed.is_empty());
    }
}
