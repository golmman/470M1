//! One writer thread owning a `Store`: it opens, compacts, batches facts or
//! commits a queued batch, drains before the result, and reports errors.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::batch::{Batch, Policy};
use super::{Error, Fact, Snapshot, Store};

/// The most records one batch frame commits.
pub const BATCH_RECORDS: usize = 4096;
/// The most wall time a pending batch waits before it commits.
pub const BATCH_WAIT: Duration = Duration::from_millis(100);

/// Lock-free committed counts a running search may read for progress.
#[derive(Clone, Debug)]
pub struct Live {
    entries: Arc<AtomicU64>,
    bytes: Arc<AtomicU64>,
}

impl Live {
    fn new(entries: u64, bytes: u64) -> Live {
        Live {
            entries: Arc::new(AtomicU64::new(entries)),
            bytes: Arc::new(AtomicU64::new(bytes)),
        }
    }

    fn publish(&self, store: &Store) {
        let (entries, bytes) = store.committed_counts();
        self.entries.store(entries, Ordering::Relaxed);
        self.bytes.store(bytes, Ordering::Relaxed);
    }

    /// The committed live entries.
    pub fn entries(&self) -> u64 {
        self.entries.load(Ordering::Relaxed)
    }

    /// The committed file bytes.
    pub fn bytes(&self) -> u64 {
        self.bytes.load(Ordering::Relaxed)
    }
}

/// What opening a database yields for a run: the writer handle, the warm
/// snapshot of facts loaded before the run, and the opening counts.
pub struct Opened {
    pub coordinator: Coordinator,
    pub snapshot: Snapshot,
    pub entries_loaded: u64,
    pub compacted: bool,
    pub ignored_tail_bytes: u64,
    /// The valid committed prefix in bytes, excluding an ignored tail.
    pub valid_bytes: u64,
}

/// What draining the writer at the end of a run reports.
pub struct Report {
    pub entries_added: u64,
    pub error: Option<Error>,
}

enum Message {
    Fact(u64, Fact),
    Facts(Vec<(u64, Fact)>),
    Finish(Sender<Report>),
    #[cfg(test)]
    Inspect(Sender<super::Stats>),
}

/// The single writer owner; clones are not made.
pub struct Coordinator {
    sender: Option<Sender<Message>>,
    handle: Option<JoinHandle<Report>>,
    failed: Arc<AtomicBool>,
    live: Live,
    path: PathBuf,
}

impl Coordinator {
    /// Opens `path` (missing is empty), compacts when due, snapshots its
    /// live facts and starts the writer.
    pub fn open(path: impl AsRef<Path>) -> Result<Opened, Error> {
        Self::open_inner(path.as_ref(), Policy::default(), true)
    }

    /// Opens `path` for a resumed run without compacting it, so an earlier
    /// checkpoint's committed byte prefix stays intact in the file.
    pub fn open_resume(path: impl AsRef<Path>) -> Result<Opened, Error> {
        Self::open_inner(path.as_ref(), Policy::default(), false)
    }

    #[cfg(test)]
    fn open_with(path: &Path, policy: Policy) -> Result<Opened, Error> {
        Self::open_inner(path, policy, true)
    }

    fn open_inner(path: &Path, policy: Policy, compact: bool) -> Result<Opened, Error> {
        let mut store = Store::open(path)?;
        let stats = store.stats();
        let entries_loaded = stats.entries;
        let ignored_tail_bytes = stats.ignored_tail_bytes;
        let compacted = if compact && stats.compaction_due {
            store.compact()?;
            true
        } else {
            false
        };
        let snapshot = Snapshot::from_store(&store);
        let current = store.stats();
        let live = Live::new(current.entries, current.bytes);
        let failed = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::channel();
        let writer_failed = Arc::clone(&failed);
        let writer_live = live.clone();
        let writer_path = path.to_path_buf();
        let handle = thread::Builder::new()
            .name("proofdb-writer".into())
            .spawn(move || {
                run(
                    store,
                    receiver,
                    policy,
                    writer_failed,
                    writer_live,
                    writer_path,
                )
            })
            .map_err(|_| Error::Worker {
                path: path.to_path_buf(),
            })?;
        Ok(Opened {
            coordinator: Coordinator {
                sender: Some(sender),
                handle: Some(handle),
                failed,
                live,
                path: path.to_path_buf(),
            },
            snapshot,
            entries_loaded,
            compacted,
            ignored_tail_bytes,
            valid_bytes: current.bytes.saturating_sub(current.ignored_tail_bytes),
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

    /// Sends one batch of accepted facts to the writer; the writer commits
    /// the batch as one frame, so the caller owns the batching window.
    pub fn add_batch(&self, facts: Vec<(u64, Fact)>) {
        if facts.is_empty() {
            return;
        }
        if let Some(sender) = &self.sender
            && sender.send(Message::Facts(facts)).is_err()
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

    /// The live committed entry and byte counts, updated after each commit.
    pub fn live(&self) -> Live {
        self.live.clone()
    }

    /// Drains the writer, commits any pending batch and joins it.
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

fn run(
    mut store: Store,
    receiver: Receiver<Message>,
    policy: Policy,
    failed: Arc<AtomicBool>,
    live: Live,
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
                    commit(&mut store, &mut error, &mut batch, &failed, &live);
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => None,
            },
            None => receiver.recv().ok(),
        };
        let Some(message) = message else {
            commit(&mut store, &mut error, &mut batch, &failed, &live);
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
                            commit(&mut store, &mut error, &mut batch, &failed, &live);
                        }
                    }
                    Ok(false) => {}
                    Err(found) => {
                        error = Some(found);
                        failed.store(true, Ordering::Release);
                    }
                }
            }
            Message::Facts(facts) => {
                if error.is_some() {
                    continue;
                }
                let mut accepted = false;
                for (key, fact) in facts {
                    if error.is_some() {
                        break;
                    }
                    match store.add(key, fact) {
                        Ok(true) => {
                            added += 1;
                            accepted = true;
                        }
                        Ok(false) => {}
                        Err(found) => {
                            error = Some(found);
                            failed.store(true, Ordering::Release);
                        }
                    }
                }
                if accepted && error.is_none() {
                    match store.commit() {
                        Ok(()) => {
                            batch.reset();
                            live.publish(&store);
                        }
                        Err(found) => {
                            error = Some(found);
                            failed.store(true, Ordering::Release);
                        }
                    }
                }
            }
            Message::Finish(reply) => {
                commit(&mut store, &mut error, &mut batch, &failed, &live);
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
    live: &Live,
) {
    if error.is_some() {
        return;
    }
    if !batch.pending() {
        return;
    }
    match store.commit() {
        Ok(()) => {
            batch.reset();
            live.publish(store);
        }
        Err(found) => {
            *error = Some(found);
            failed.store(true, Ordering::Release);
        }
    }
}

#[cfg(test)]
mod tests;
