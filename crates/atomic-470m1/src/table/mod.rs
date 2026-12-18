//! The search's bounded memory: a fixed-size table of proof and disproof
//! numbers, in clusters of four entries that share a cache line, behind a
//! filter of the positions it may hold while the filter is sparse. A new
//! entry replaces the one whose search took the least work, the cheapest to
//! redo.
//!
//! Threads may share a table (`shared`). An entry is two words, written one
//! after the other, so a thread can read one word of an entry that another
//! is writing; shared, an entry's check bits are kept mixed with its second
//! word, so that a slot read half old and half new reads as another
//! position's, a miss. The filter's bits are then set by atomic operations
//! (`insert_shared`), so that none is lost, and not counted, which would
//! have the threads wait on one another for the count: a sample of the
//! filter says when it is dense (`filter_is_dense`), and `drop_filter`
//! stops reading it.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/table.rs`): the
//! single-threaded table. From provari `v0.5.0` (`src/table.rs`): the shared
//! slots (two `AtomicU64`, the check bits mixed with the second word by
//! `mix`), the shared filter insert by `fetch_or`,
//! `filter_is_dense`/`drop_filter`/`count`, `Padded` and `add`. See
//! `PROVENANCE.md`.

mod filter;
mod pages;

use std::collections::TryReserveError;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize};

pub(crate) use filter::Padded;
use filter::{Filter, add};
pub use pages::prefetch;
pub(crate) use pages::{Pages, Zeroed, large};

impl Table {
    /// The number of clusters, for a checkpoint's shape check.
    pub(crate) fn cluster_count(&self) -> usize {
        self.clusters.len()
    }

    /// One slot's raw words, for a checkpoint.
    pub(crate) fn snapshot_slot(&self, cluster: usize, slot: usize) -> (u64, u64) {
        let slot = &self.clusters[cluster].slots[slot];
        (slot.head.load(Relaxed), slot.tail.load(Relaxed))
    }

    /// Restores one slot's raw words from a checkpoint.
    pub(crate) fn restore_slot(&self, cluster: usize, slot: usize, head: u64, tail: u64) {
        let slot = &self.clusters[cluster].slots[slot];
        slot.head.store(head, Relaxed);
        slot.tail.store(tail, Relaxed);
    }

    /// The table's filter words, set count and filtering flag.
    pub(crate) fn snapshot_filter(&self) -> (Vec<u64>, usize, bool) {
        let (words, set) = self.filter.snapshot();
        (words, set, self.filtering.load(Relaxed))
    }

    /// Restores the filter words, set count, filtering flag and insertion
    /// count, validating the shape against the fresh table.
    pub(crate) fn restore_filter(
        &self,
        words: &[u64],
        set: usize,
        filtering: bool,
        inserted: usize,
    ) -> bool {
        if !self.filter.restore(words, set) {
            return false;
        }
        self.filtering.store(filtering, Relaxed);
        self.inserted.store(inserted, Relaxed);
        true
    }

    /// The filter's insertion count, for a checkpoint.
    pub(crate) fn snapshot_inserted(&self) -> usize {
        self.inserted.load(Relaxed)
    }
}

#[cfg(test)]
mod tests;

/// What the table knows about a position.
#[derive(Clone, Copy)]
pub enum Known {
    Open {
        proof: u32,
        disproof: u32,
    },
    /// The attacker cannot win from here: on any line, or only while the
    /// position with these check bits is on the line, and from this 50-move
    /// counter upward.
    Refuted {
        cycle: Option<u32>,
        from: u32,
    },
    /// The attacker mates at once with the move of these bits, believed only
    /// once checked: another position can share the entry.
    Mate(u16),
}

/// Bits of a hash that tell positions in the same cluster apart; never zero,
/// which marks an empty slot.
pub fn check(hash: u64) -> u32 {
    ((hash >> 32) as u32).max(1)
}

/// One entry, in two words: the kept check bits and the first number, then
/// the disproof number and the meta, the work behind the entry, saturating,
/// above the refutation's counter. The first number is the proof number, for
/// a refutation (disproof zero) the repeated position's check bits, and for
/// a mate in one zero, with its move's bits as the disproof number. Shared,
/// the kept check bits are the position's mixed with the second word.
#[derive(Default)]
struct Slot {
    head: AtomicU64,
    tail: AtomicU64,
}

// SAFETY: two atomic integers, which default to zero.
unsafe impl Zeroed for Slot {}

const WORK_MAX: u64 = (1 << 24) - 1;

/// The work behind an entry, from its second word.
fn work_of(tail: u64) -> u32 {
    (tail >> 40) as u32
}

/// What an entry's second word mixes into its check bits when threads share
/// the table.
fn mix(tail: u64) -> u32 {
    tail as u32 ^ (tail >> 32) as u32
}

#[derive(Default)]
#[repr(C, align(64))]
struct Cluster {
    slots: [Slot; 4],
}

// SAFETY: four slots, each two atomic integers that default to zero.
unsafe impl Zeroed for Cluster {}

pub struct Table {
    clusters: Pages<Cluster>,
    /// The bits `index` turns a hash's low half by: as many as the clusters
    /// have where they are a power of two, so that the half's lowest bits
    /// pick the cluster, as a mask would; else none.
    turn: u32,
    filter: Filter,
    /// Filter insertions since it was last rebuilt from the table: evicted
    /// positions leave their bits behind. Shared, the threads count their
    /// own and add them up now and then (`count`).
    inserted: AtomicUsize,
    /// Whether the filter is read. Once a quarter of its bits are set, it
    /// turns away too few positions to pay for the wait on its word before
    /// the tables' reads, and it is dropped: every position may then be
    /// held. A rebuild that comes out sparser takes it back.
    filtering: AtomicBool,
    /// Whether threads share the table.
    shared: bool,
}

impl Table {
    /// A table of at most `megabytes`, and at least one cluster, for threads
    /// to share or not, unless its memory cannot be had.
    pub fn new(megabytes: usize, shared: bool) -> Result<Table, TryReserveError> {
        let clusters = (megabytes.saturating_mul(1 << 20) / size_of::<Cluster>()).max(1);
        // No more than `index` reaches, 2^32 (256 GB).
        let clusters = clusters.min(usize::try_from(1u64 << 32).unwrap_or(usize::MAX));
        let turn = if clusters.is_power_of_two() {
            clusters.trailing_zeros()
        } else {
            0
        };
        // Eight bits an entry, as long as the filter stays in the cache.
        let bits = (clusters * 32).next_power_of_two().clamp(1 << 20, 1 << 25);
        Ok(Table {
            clusters: large(clusters)?,
            turn,
            filter: Filter::new(bits)?,
            inserted: AtomicUsize::new(0),
            filtering: AtomicBool::new(true),
            shared,
        })
    }

    /// Starts loading the cluster a position would be in, so that a lookup
    /// soon after does not wait for memory.
    pub fn prefetch(&self, hash: u64) {
        prefetch(&self.clusters[self.index(hash)]);
    }

    pub fn get(&self, hash: u64) -> Option<Known> {
        if !self.may_hold(hash) {
            return None;
        }
        let check = check(hash);
        let (head, tail) = self.cluster(hash).slots.iter().find_map(|slot| {
            let head = slot.head.load(Relaxed);
            if self.shared {
                let tail = slot.tail.load(Relaxed);
                (head as u32 ^ mix(tail) == check).then_some((head, tail))
            } else {
                (head as u32 == check).then(|| (head, slot.tail.load(Relaxed)))
            }
        })?;
        let (first, disproof, meta) = ((head >> 32) as u32, tail as u32, (tail >> 32) as u32);
        Some(if disproof != 0 {
            if first != 0 {
                Known::Open {
                    proof: first,
                    disproof,
                }
            } else {
                Known::Mate(disproof as u16)
            }
        } else {
            Known::Refuted {
                cycle: (first != 0).then_some(first),
                from: meta & 0xff,
            }
        })
    }

    /// Stores what is known with the work behind it, over the position's old
    /// entry, an empty slot, or the entry with the least work.
    #[inline(always)]
    pub fn put(&self, hash: u64, known: Known, work: u64) {
        let check = check(hash);
        let (first, disproof, from) = match known {
            Known::Open { proof, disproof } => {
                debug_assert!(proof != 0, "a win is a mate in one or kept as a proof");
                (proof, disproof.max(1), 0)
            }
            Known::Refuted { cycle, from } => (cycle.unwrap_or(0), 0, from.min(0xff)),
            // A move's bits are never zero.
            Known::Mate(m) => (0, u32::from(m), 0),
        };
        let meta = ((work.min(WORK_MAX) as u32) << 8) | from;
        let tail = u64::from(disproof) | u64::from(meta) << 32;
        let kept = if self.shared {
            check ^ mix(tail)
        } else {
            check
        };
        let head = u64::from(kept) | u64::from(first) << 32;
        let slots = &self.clusters[self.index(hash)].slots;
        let target = match slots.iter().position(|slot| self.check_of(slot) == check) {
            Some(same) => same,
            None => (0..slots.len())
                .min_by_key(|&i| {
                    let slot = &slots[i];
                    (self.check_of(slot) != 0, work_of(slot.tail.load(Relaxed)))
                })
                .unwrap_or(0),
        };
        slots[target].head.store(head, Relaxed);
        slots[target].tail.store(tail, Relaxed);
        self.insert(check);
        if !self.shared {
            add(&self.inserted, 1, false);
        }
    }

    /// The check bits of a slot's position, zero for none.
    fn check_of(&self, slot: &Slot) -> u32 {
        let head = slot.head.load(Relaxed) as u32;
        if self.shared {
            head ^ mix(slot.tail.load(Relaxed))
        } else {
            head
        }
    }

    /// The share of slots taken, from up to 65,536 clusters spread over the
    /// table.
    pub fn fill(&self) -> f64 {
        self.fill_sample(65_536)
    }

    /// `fill` from up to `most` clusters: the progress log accepts a coarser
    /// sample than the filter's rebuild estimate.
    pub(crate) fn fill_sample(&self, most: usize) -> f64 {
        let step = (self.clusters.len() / most).max(1);
        let sampled = self.clusters.iter().step_by(step);
        let (taken, slots) = sampled.fold((0, 0), |(taken, slots), cluster| {
            let held = cluster
                .slots
                .iter()
                .filter(|slot| self.check_of(slot) != 0)
                .count();
            (taken + held, slots + cluster.slots.len())
        });
        taken as f64 / slots as f64
    }

    /// A position's cluster, from the low half of its hash, which its check
    /// leaves: the half's share of the clusters, by a multiply and a shift.
    fn index(&self, hash: u64) -> usize {
        let low = (hash as u32).rotate_right(self.turn);
        ((u64::from(low) * self.clusters.len() as u64) >> 32) as usize
    }

    fn cluster(&self, hash: u64) -> &Cluster {
        &self.clusters[self.index(hash)]
    }
}
