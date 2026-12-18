//! The table's filter: a one-hash Bloom filter over check bits, a clear bit
//! meaning a position is held nowhere. Shared, its bits are set by atomic
//! steps and its density read from a sample.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/table.rs`); the shared
//! `insert_shared` and the `dense` sample are provari `v0.5.0`
//! (`src/table.rs`). See `PROVENANCE.md`.

use std::collections::TryReserveError;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicU64, AtomicUsize};

use super::pages::{Pages, large, prefetch};
use super::{Table, check};

/// The words of the filter that `dense` reads: 4,096 bits, whose share set
/// is off the whole filter's by some 0.7 points at a quarter.
const SAMPLE: usize = 64;

/// A one-hash Bloom filter over check bits: a clear bit means a position is
/// held nowhere, which a bit in the cache tells sooner than the table.
pub(super) struct Filter {
    words: Pages<AtomicU64>,
    mask: u32,
    /// The bits set; threads that share the filter count nothing, they read
    /// `dense` instead.
    set: AtomicUsize,
}

impl Filter {
    pub(super) fn new(bits: usize) -> Result<Filter, TryReserveError> {
        Ok(Filter {
            words: large(bits / 64)?,
            mask: (bits - 1) as u32,
            set: AtomicUsize::new(0),
        })
    }

    pub(super) fn bits(&self) -> usize {
        self.words.len() * 64
    }

    /// The bits set.
    pub(super) fn set(&self) -> usize {
        self.set.load(Relaxed)
    }

    /// Sets a position's bit, and counts it if it is new. One thread's table:
    /// no atomic step, which costs it nothing.
    pub(super) fn insert(&self, check: u32) {
        let (word, mask) = self.bit(check);
        let old = word.load(Relaxed);
        word.store(old | mask, Relaxed);
        if old & mask == 0 {
            self.set.store(self.set.load(Relaxed) + 1, Relaxed);
        }
    }

    /// `insert` for threads that share the filter, which counts nothing: by
    /// an atomic step, so that two threads setting bits of one word keep
    /// both, and only for a clear bit, as the step takes the word's line
    /// from the other threads' caches.
    pub(super) fn insert_shared(&self, check: u32) {
        let (word, mask) = self.bit(check);
        if word.load(Relaxed) & mask == 0 {
            word.fetch_or(mask, Relaxed);
        }
    }

    /// Whether a quarter of the bits are set, as far as `SAMPLE` words spread
    /// over the filter tell: positions' check bits fall anywhere alike.
    pub(super) fn dense(&self) -> bool {
        let step = (self.words.len() / SAMPLE).max(1);
        let (set, words) = self
            .words
            .iter()
            .step_by(step)
            .fold((0, 0), |(set, words), word| {
                (set + word.load(Relaxed).count_ones() as usize, words + 1)
            });
        set * 4 > words * 64
    }

    /// A position's word and its bit in it.
    fn bit(&self, check: u32) -> (&AtomicU64, u64) {
        let bit = check & self.mask;
        (&self.words[(bit >> 6) as usize], 1 << (bit & 63))
    }

    pub(super) fn prefetch(&self, check: u32) {
        prefetch(&self.words[((check & self.mask) >> 6) as usize]);
    }

    pub(super) fn contains(&self, check: u32) -> bool {
        let bit = check & self.mask;
        self.words[(bit >> 6) as usize].load(Relaxed) & (1 << (bit & 63)) != 0
    }

    /// The filter's words and set count, for a checkpoint.
    pub(super) fn snapshot(&self) -> (Vec<u64>, usize) {
        (
            self.words.iter().map(|word| word.load(Relaxed)).collect(),
            self.set.load(Relaxed),
        )
    }

    /// Restores the filter's words and set count, if the shape matches.
    pub(super) fn restore(&self, words: &[u64], set: usize) -> bool {
        if words.len() != self.words.len() || set > self.bits() {
            return false;
        }
        for (word, &value) in self.words.iter().zip(words) {
            word.store(value, Relaxed);
        }
        self.set.store(set, Relaxed);
        true
    }

    /// Only while no other thread is in the table.
    pub(super) fn clear(&self) {
        for word in self.words.iter() {
            word.store(0, Relaxed);
        }
        self.set.store(0, Relaxed);
    }
}

impl Table {
    /// Starts loading the filter's word for a position, so that `may_hold`
    /// soon after does not wait for memory: one thread, only while the
    /// filter is read.
    pub fn prefetch_filter(&self, hash: u64) {
        if self.shared || self.filtering() {
            self.filter.prefetch(check(hash));
        }
    }

    /// Whether the table, or anything noted with `note`, may hold the
    /// position.
    pub fn may_hold(&self, hash: u64) -> bool {
        !self.filtering() || self.filter.contains(check(hash))
    }

    /// The filter's bits, for `dense`'s share and tests.
    pub fn filter_bits(&self) -> usize {
        self.filter.bits()
    }

    /// Whether the filter is still read.
    pub fn filtering(&self) -> bool {
        self.filtering.load(Relaxed)
    }

    /// Marks a position held elsewhere, such as among the proofs.
    pub fn note(&self, hash: u64) {
        self.insert(check(hash));
    }

    /// Sets a position's bit while the filter is read, and for a table of
    /// its own drops the filter once a quarter of its bits are set; shared,
    /// the search drops it once a sample says so (`filter_is_dense`).
    pub(super) fn insert(&self, check: u32) {
        if !self.filtering() {
            return;
        }
        if self.shared {
            self.filter.insert_shared(check);
        } else {
            self.filter.insert(check);
            if self.filter.set() * 4 > self.filter.bits() {
                self.filtering.store(false, Relaxed);
            }
        }
    }

    /// Adds a thread's filter insertions to the count since the last
    /// rebuild, as threads that share the table do now and then.
    pub fn count(&self, insertions: usize) {
        add(&self.inserted, insertions, self.shared);
    }

    /// Shared: whether the filter is still read though a sample of it is a
    /// quarter set, so that it should be dropped (`drop_filter`).
    pub fn filter_is_dense(&self) -> bool {
        self.filtering() && self.filter.dense()
    }

    /// Shared: stops reading the filter, while the other threads wait.
    pub fn drop_filter(&self) {
        self.filtering.store(false, Relaxed);
    }

    /// Whether enough has been stored since the filter was last rebuilt to
    /// rebuild it: evicted positions leave their bits behind, and a dropped
    /// filter may come out sparse enough to read again.
    pub fn filter_is_stale(&self) -> bool {
        self.inserted.load(Relaxed) > self.clusters.len() * 8
    }

    /// Rebuilds the filter from the table and the positions held elsewhere,
    /// at most `held` of them, and reads it if it comes out sparse. A
    /// dropped filter is rebuilt only if it may: a quarter of its bits set
    /// takes about 0.29 positions a bit, and a large table holds far more.
    /// Shared, only while no other thread is in the table.
    pub fn rebuild_filter(&self, elsewhere: impl Iterator<Item = u64>, held: usize) {
        self.inserted.store(0, Relaxed);
        let positions = self.fill() * (self.clusters.len() * 4) as f64 + held as f64;
        if !self.filtering() && positions > 0.29 * self.filter.bits() as f64 {
            return;
        }
        self.filter.clear();
        for cluster in self.clusters.iter() {
            for slot in &cluster.slots {
                let check = self.check_of(slot);
                if check != 0 {
                    self.filter.insert(check);
                }
            }
        }
        for hash in elsewhere {
            self.filter.insert(check(hash));
        }
        self.filtering
            .store(self.filter.set() * 4 <= self.filter.bits(), Relaxed);
    }
}

/// A value on cache lines of its own: 128 bytes, as processors fetch lines
/// in pairs or have lines that long, so that threads that change it often do
/// not take the lines from those that read what would sit beside it.
#[derive(Default)]
#[repr(align(128))]
pub(crate) struct Padded<T>(pub T);

impl<T> std::ops::Deref for Padded<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

/// Adds to a count: by an atomic step where threads share it, else by a
/// plain one, which costs one thread nothing.
pub(super) fn add(count: &AtomicUsize, value: usize, shared: bool) {
    if shared {
        count.fetch_add(value, Relaxed);
    } else {
        count.store(count.load(Relaxed) + value, Relaxed);
    }
}
