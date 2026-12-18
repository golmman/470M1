//! Proven positions in a fixed amount of memory. An entry keeps a
//! position's whole key, the winning move where the attacker is to move, the
//! proof's length in attacker moves and the highest 50-move counter it holds
//! at, in 12 bytes, in an open-addressing table: an entry sits at the first
//! free slot from its key's place on, wrapping past the table's end. A
//! position keeps its shortest proof and any longer ones that hold at higher
//! counters.
//!
//! Proofs are not dropped one by one: no line of a proof can repeat a
//! position because lengths shrink along it, and a proof found again after
//! being dropped could be longer than its parent assumed. So the table takes
//! proofs until it is nine tenths full, then refuses them; its lookups slow
//! down as it fills, which still beats stopping. Mates in one are marked, so
//! that the search can drop them all when the table first fills
//! (`drop_mates`) and work each out again where it needs one.
//!
//! Threads may share the table (`shared`). Its slots then fall into
//! stretches of `stretch` slots, each with a version: a thread that changes
//! slots locks every stretch its run walks, making the versions odd, and
//! unlocks them with the next even ones. A lookup reads the versions of the
//! stretches it walks, walks, and reads them again; a changed or odd one
//! means the walk may have read torn words, and it starts over. Because the
//! table is unordered and wraps, the locks are cyclic (`Locks`): the
//! stretches locked are the contiguous cyclic run from the first slot's
//! stretch.
//!
//! Why cyclic locking cannot deadlock: every change locks stretches in the
//! order its run walks them, so two changes could wait on each other only
//! around the whole table. For that, a change's run would have to walk
//! through every stretch, which needs every walked slot taken: all free
//! slots — at least a tenth of the table, which `most` guarantees — would
//! have to lie in the at most `MAX_THREADS` unwalked head stretches of the
//! waiting changes, that is, under `MAX_THREADS * stretch <= entries / 20`
//! slots. A tenth does not fit under a twentieth.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/proofs.rs`): the
//! single-threaded proof table. From provari `v0.5.0` (`src/proofs.rs`): the
//! stretch versions (`Locks`, `lock`, `wait`, the versioned `read` and
//! `read_locked`, the shared `take`), adapted onto this unordered 12-byte
//! table with wrap-around; provari's ordered table and `drop_short` are not
//! taken. See `PROVENANCE.md`.

mod entry;
mod shared;

use std::collections::TryReserveError;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicU32, AtomicUsize};

use crate::table::{Padded, Pages, large};

pub use entry::Proof;
use entry::{Entry, FREE, REPLACED, Slot, key};

/// What the search tells a hook about accepted proofs and warm lookups.
/// The default `NoSink` is a no-op and is inlined out of the search.
pub trait ProofSink: Send + Sync {
    /// A fact was just written into the proof table under the raw full hash.
    fn accept(&self, _hash: u64, _proof: Proof) {}

    /// A read-only warm fact on an in-memory proof-table miss.
    fn warm(&self, _hash: u64, _counter: u32) -> Option<Proof> {
        None
    }

    /// Whether the sink's failure should stop the search.
    fn stopped(&self) -> bool {
        false
    }
}

/// The default no-op sink: no database path is compiled out of the search.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoSink;

impl ProofSink for NoSink {}

/// What `Proofs::insert` did with one entry.
pub(super) enum Inserted {
    Written,
    Known,
    Full,
}

#[cfg(test)]
mod tests;

/// The most threads that may share a table: `Stage B`'s `Threads` checks
/// against it. The bound keeps the `Locks` deadlock argument true.
pub const MAX_THREADS: usize = 64;

pub struct Proofs {
    entries: Pages<Slot>,
    /// The stretches' versions when threads share the table, else none.
    versions: Vec<AtomicU32>,
    /// The slots in a stretch, a power of two, small enough that the
    /// `Locks` deadlock argument holds (`entries / 20` at `MAX_THREADS`).
    stretch: usize,
    /// Slots taken, replaced ones included, and the most there may be.
    used: Padded<AtomicUsize>,
    most: usize,
}

impl Proofs {
    /// A table of at most `megabytes`, and at least a few entries, for
    /// threads to share or not, unless its memory cannot be had.
    pub fn new(megabytes: usize, shared: bool) -> Result<Proofs, TryReserveError> {
        let entries = (megabytes.saturating_mul(1 << 20) / size_of::<Slot>()).max(4);
        Self::with_entries(entries, shared)
    }

    fn with_entries(entries: usize, shared: bool) -> Result<Proofs, TryReserveError> {
        let stretch = shared::prev_power_of_two(entries / 1280).clamp(1, 2048);
        Ok(Proofs {
            entries: large(entries)?,
            versions: if shared {
                (0..entries.div_ceil(stretch))
                    .map(|_| AtomicU32::new(0))
                    .collect()
            } else {
                Vec::new()
            },
            stretch,
            used: Padded(AtomicUsize::new(0)),
            most: entries - (entries / 10).max(1),
        })
    }

    fn shared(&self) -> bool {
        !self.versions.is_empty()
    }

    /// The shortest proof of a position that holds at this counter.
    pub fn get(&self, hash: u64, counter: u32) -> Option<Proof> {
        let key = key(hash);
        if self.shared() {
            return self.read(key, counter);
        }
        let mut index = self.start(key);
        let mut best = None;
        loop {
            let held = self.entries[index].key();
            if held == FREE {
                return best;
            }
            if held == key {
                let proof = Entry::with_rest(key, self.entries[index].rest()).proof();
                if proof.limit >= counter
                    && best.is_none_or(|known: Proof| proof.length < known.length)
                {
                    best = Some(proof);
                }
            }
            index = self.next(index);
        }
    }

    /// Adds a proof unless a known one is as short and holds as far, and
    /// drops the known ones it beats on both. Returns false if the table is
    /// too full to take it.
    pub fn add(&self, hash: u64, proof: Proof) -> bool {
        self.add_with_sink_flag(hash, proof, false, &NoSink)
    }

    /// Adds a mate in one, as `add` does, marked for `drop_mates`.
    pub fn add_mate(&self, hash: u64, proof: Proof) -> bool {
        self.add_with_sink_flag(hash, proof, true, &NoSink)
    }

    pub(crate) fn add_with_sink<S: ProofSink>(&self, hash: u64, proof: Proof, sink: &S) -> bool {
        self.add_with_sink_flag(hash, proof, false, sink)
    }

    pub(crate) fn add_mate_with_sink<S: ProofSink>(
        &self,
        hash: u64,
        proof: Proof,
        sink: &S,
    ) -> bool {
        self.add_with_sink_flag(hash, proof, true, sink)
    }

    fn add_with_sink_flag<S: ProofSink>(
        &self,
        hash: u64,
        proof: Proof,
        mate: bool,
        sink: &S,
    ) -> bool {
        match self.insert(Entry::new(key(hash), proof, mate)) {
            Inserted::Written => {
                sink.accept(hash, proof);
                true
            }
            Inserted::Known => true,
            Inserted::Full => false,
        }
    }

    /// Drops every mate in one, and the slots of replaced proofs, and packs
    /// the rest back in place: from a slot free before, which no run
    /// crosses, each proof in turn moves back to the first free slot from
    /// its key's place, at worst its own, so that every run stays whole.
    /// Returns how many mates it dropped. Shared, only while no other
    /// thread is in the table.
    pub fn drop_mates(&self) -> usize {
        let Some(free) = self.entries.iter().position(|entry| entry.key() == FREE) else {
            return 0;
        };
        let mut dropped = 0;
        self.used.store(0, Relaxed);
        let mut index = free;
        for _ in 1..self.entries.len() {
            index = self.next(index);
            if self.entries[index].key() == FREE {
                continue;
            }
            let entry = self.entries[index].load();
            self.entries[index].store_key(FREE);
            if entry.key() == REPLACED {
                continue;
            }
            if entry.mate() {
                dropped += 1;
                continue;
            }
            let mut slot = self.start(entry.key());
            while self.entries[slot].key() != FREE {
                slot = self.next(slot);
            }
            self.entries[slot].store(entry);
            self.used.store(self.used.load(Relaxed) + 1, Relaxed);
        }
        dropped
    }

    /// The number of slots, for a checkpoint's shape check.
    pub(crate) fn slot_count(&self) -> usize {
        self.entries.len()
    }

    /// One slot's raw key and rest words, for a checkpoint.
    pub(crate) fn snapshot_slot(&self, index: usize) -> (u64, u32) {
        (self.entries[index].key(), self.entries[index].rest())
    }

    /// Restores one slot's raw words from a checkpoint.
    pub(crate) fn restore_slot(&self, index: usize, key: u64, rest: u32) {
        self.entries[index].store_parts(key, rest);
    }

    /// The table's used-slot count, for a checkpoint.
    pub(crate) fn snapshot_used(&self) -> usize {
        self.used.load(Relaxed)
    }

    /// Restores the used-slot count from a checkpoint.
    pub(crate) fn restore_used(&self, used: usize) {
        self.used.store(used, Relaxed);
    }

    /// Starts loading the first slot of a position's run (see
    /// `table::prefetch`), and the next one, whose line holds the end of the
    /// first where it crosses into another.
    pub fn prefetch(&self, hash: u64) {
        let start = self.start(key(hash));
        crate::table::prefetch(&self.entries[start]);
        if let Some(next) = self.entries.get(start + 1) {
            crate::table::prefetch(next);
        }
    }

    /// The slots taken, replaced ones included: at least the positions
    /// held.
    pub fn taken(&self) -> usize {
        self.used.load(Relaxed)
    }

    /// The share of slots taken, for progress.
    pub fn fill(&self) -> f64 {
        self.taken() as f64 / self.entries.len() as f64
    }

    /// The keys of every position held, for rebuilding a filter. Shared,
    /// only while no other thread is in the table.
    pub fn keys(&self) -> impl Iterator<Item = u64> + '_ {
        self.entries
            .iter()
            .map(Slot::key)
            .filter(|&key| key != FREE && key != REPLACED)
    }

    /// A key's place: any number of slots, by multiplying.
    fn start(&self, key: u64) -> usize {
        ((u128::from(key) * self.entries.len() as u128) >> 64) as usize
    }

    /// The stretch a slot is in.
    fn stretch_of(&self, index: usize) -> usize {
        index / self.stretch
    }

    /// The slot after `index`, the first after the last.
    fn next(&self, index: usize) -> usize {
        if index + 1 == self.entries.len() {
            0
        } else {
            index + 1
        }
    }

    /// The slots a key's entries may be in: from its place on, wrapping past
    /// the table's end, up to the first free slot.
    fn walk(&self, key: u64) -> impl Iterator<Item = usize> + '_ {
        let size = self.entries.len();
        let start = self.start(key);
        (start..size)
            .chain(0..start)
            .take_while(|&index| self.entries[index].key() != FREE)
    }
}
