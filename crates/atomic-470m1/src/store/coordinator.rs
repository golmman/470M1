//! One writer thread owning a `Store`: it opens and compacts the database,
//! batches accepted facts into frames of at most 4096 records or 100 ms
//! after the first pending entry, drains before a result is printed, and
//! reports the first store error while stopping the search.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::{Error, Fact, Snapshot, Store};

/// The most records one batch frame commits.
pub const BATCH_RECORDS: usize = 4096;
/// The most wall time a pending batch waits before it commits.
pub const BATCH_WAIT: Duration = Duration::from_millis(100);

/// What opening a database yields for a run: the writer handle, the warm
/// snapshot of facts loaded before the run, and the opening counts.
pub struct Opened {
    pub coordinator: Coordinator,
    pub snapshot: Snapshot,
    pub entries_loaded: u64,
    pub compacted: bool,
    pub ignored_tail_bytes: u64,
}

/// What draining the writer at the end of a run reports.
pub struct Report {
    pub entries_added: u64,
    pub error: Option<Error>,
}

enum Message {
    Fact(u64, Fact),
    Finish(Sender<Report>),
    #[cfg(test)]
    Inspect(Sender<super::Stats>),
}

struct Policy {
    records: usize,
    wait: Duration,
}

impl Default for Policy {
    fn default() -> Policy {
        Policy {
            records: BATCH_RECORDS,
            wait: BATCH_WAIT,
        }
    }
}

/// A single owner of the writer thread; clones are not made. All search
/// threads reach it through an app-owned handle.
pub struct Coordinator {
    sender: Option<Sender<Message>>,
    handle: Option<JoinHandle<Report>>,
    failed: Arc<AtomicBool>,
    path: PathBuf,
}

impl Coordinator {
    /// Opens `path` (missing is an empty database), compacts it when the B1
    /// trigger says so, snapshots its live facts and starts the writer.
    pub fn open(path: impl AsRef<Path>) -> Result<Opened, Error> {
        Self::open_with(path.as_ref(), Policy::default())
    }

    fn open_with(path: &Path, policy: Policy) -> Result<Opened, Error> {
        let mut store = Store::open(path)?;
        let stats = store.stats();
        let entries_loaded = stats.entries;
        let ignored_tail_bytes = stats.ignored_tail_bytes;
        let compacted = if stats.compaction_due {
            store.compact()?;
            true
        } else {
            false
        };
        let snapshot = Snapshot::from_store(&store);
        let failed = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::channel();
        let writer_failed = Arc::clone(&failed);
        let writer_path = path.to_path_buf();
        let handle = thread::Builder::new()
            .name("proofdb-writer".into())
            .spawn(move || run(store, receiver, policy, writer_failed, writer_path))
            .map_err(|_| Error::Worker {
                path: path.to_path_buf(),
            })?;
        Ok(Opened {
            coordinator: Coordinator {
                sender: Some(sender),
                handle: Some(handle),
                failed,
                path: path.to_path_buf(),
            },
            snapshot,
            entries_loaded,
            compacted,
            ignored_tail_bytes,
        })
    }

    /// Sends one accepted fact to the writer; ignored after the first error.
    pub fn add(&self, key: u64, fact: Fact) {
        if let Some(sender) = &self.sender
            && sender.send(Message::Fact(key, fact)).is_err()
        {
            self.failed.store(true, Ordering::Release);
        }
    }

    /// Whether the writer has hit an error and the search should stop.
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }

    /// The shared flag the writer sets on its first error.
    pub fn failed_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.failed)
    }

    /// Drains the writer, commits any pending batch and joins the thread.
    pub fn finish(mut self) -> Report {
        self.finish_inner()
    }

    fn finish_inner(&mut self) -> Report {
        let Some(sender) = self.sender.take() else {
            return Report {
                entries_added: 0,
                error: Some(Error::Worker {
                    path: self.path.clone(),
                }),
            };
        };
        let (reply, received) = mpsc::channel();
        if sender.send(Message::Finish(reply)).is_err() {
            drop(sender);
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
            return Report {
                entries_added: 0,
                error: Some(Error::Worker {
                    path: self.path.clone(),
                }),
            };
        }
        drop(sender);
        let mut report = match received.recv() {
            Ok(report) => report,
            Err(_) => Report {
                entries_added: 0,
                error: Some(Error::Worker {
                    path: self.path.clone(),
                }),
            },
        };
        if let Some(handle) = self.handle.take()
            && handle.join().is_err()
        {
            report.error = Some(Error::Worker {
                path: self.path.clone(),
            });
        }
        report
    }

    #[cfg(test)]
    fn inspect(&self) -> super::Stats {
        let sender = self.sender.as_ref().expect("test coordinator open");
        let (reply, received) = mpsc::channel();
        sender.send(Message::Inspect(reply)).expect("inspect send");
        received.recv().expect("inspect reply")
    }
}

impl Drop for Coordinator {
    fn drop(&mut self) {
        if self.sender.is_some() {
            let _ = self.finish_inner();
        }
    }
}

/// Batches accepted facts: a commit is due at `records` or `wait` after the
/// first pending entry. Time is passed in, so tests inject it.
struct Batch {
    records: usize,
    wait: Duration,
    since: usize,
    first: Option<Instant>,
}

impl Batch {
    fn new(records: usize, wait: Duration) -> Batch {
        Batch {
            records,
            wait,
            since: 0,
            first: None,
        }
    }

    fn note(&mut self, now: Instant) {
        if self.since == 0 {
            self.first = Some(now);
        }
        self.since += 1;
    }

    fn due(&self, now: Instant) -> bool {
        self.since > 0
            && (self.since >= self.records
                || self
                    .first
                    .is_some_and(|first| now.duration_since(first) >= self.wait))
    }

    fn timeout(&self, now: Instant) -> Option<Duration> {
        let first = self.first?;
        Some((first + self.wait).saturating_duration_since(now))
    }

    fn reset(&mut self) {
        self.since = 0;
        self.first = None;
    }
}

fn run(
    mut store: Store,
    receiver: Receiver<Message>,
    policy: Policy,
    failed: Arc<AtomicBool>,
    path: PathBuf,
) -> Report {
    let mut added = 0u64;
    let mut error: Option<Error> = None;
    let mut batch = Batch::new(policy.records, policy.wait);
    loop {
        let timeout = if error.is_none() {
            batch.timeout(Instant::now())
        } else {
            None
        };
        let message = match timeout {
            Some(wait) => match receiver.recv_timeout(wait) {
                Ok(message) => Some(message),
                Err(RecvTimeoutError::Timeout) => {
                    commit(&mut store, &mut error, &mut batch, &failed);
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => None,
            },
            None => receiver.recv().ok(),
        };
        let Some(message) = message else {
            commit(&mut store, &mut error, &mut batch, &failed);
            return Report {
                entries_added: added,
                error,
            };
        };
        match message {
            Message::Fact(key, fact) => {
                if error.is_some() {
                    continue;
                }
                match store.add(key, fact) {
                    Ok(true) => {
                        added += 1;
                        batch.note(Instant::now());
                        if batch.due(Instant::now()) {
                            commit(&mut store, &mut error, &mut batch, &failed);
                        }
                    }
                    Ok(false) => {}
                    Err(found) => {
                        error = Some(found);
                        failed.store(true, Ordering::Release);
                    }
                }
            }
            Message::Finish(reply) => {
                commit(&mut store, &mut error, &mut batch, &failed);
                let report = Report {
                    entries_added: added,
                    error,
                };
                let _ = reply.send(report);
                return Report {
                    entries_added: 0,
                    error: Some(Error::Worker { path }),
                };
            }
            #[cfg(test)]
            Message::Inspect(reply) => {
                let _ = reply.send(store.stats());
            }
        }
    }
}

fn commit(
    store: &mut Store,
    error: &mut Option<Error>,
    batch: &mut Batch,
    failed: &Arc<AtomicBool>,
) {
    if error.is_some() {
        return;
    }
    if batch.since == 0 {
        return;
    }
    match store.commit() {
        Ok(()) => batch.reset(),
        Err(found) => {
            *error = Some(found);
            failed.store(true, Ordering::Release);
        }
    }
}

#[cfg(test)]
mod tests;
