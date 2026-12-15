//! The shared proof table's synchronisation: the stretch versions, the
//! seqlock `read` and its locked fallback, and `Locks`, the cyclic run of
//! stretch locks a change holds.
//!
//! Provenance: adapted from provari `v0.5.0` (`src/proofs.rs`'s `Locks`,
//! `lock`, `wait`, `read` and `read_locked`), made cyclic for this unordered
//! table's wrap-around runs. See `PROVENANCE.md`.

use std::sync::atomic::Ordering::{Acquire, Relaxed, Release};
use std::sync::atomic::{AtomicU32, fence};

use super::entry::{Entry, FREE, REPLACED, key};
use super::{Inserted, Proof, Proofs};

impl Proofs {
    /// `get` while threads share the table: the walk from the key's place,
    /// again until no stretch it read changed meanwhile.
    pub(super) fn read(&self, key: u64, counter: u32) -> Option<Proof> {
        let mut walks = 0u32;
        'walk: loop {
            walks += 1;
            wait(walks);
            // The stretches read and their versions; a run seldom crosses
            // one stretch's end, and one that crosses four is read locked.
            let mut read = [(0, 0); 4];
            let mut stretches = 0;
            let mut best: Option<Proof> = None;
            for index in self.walk(key) {
                let stretch = index / self.stretch;
                if stretches == 0 || read[stretches - 1].0 != stretch {
                    if stretches == read.len() {
                        return self.read_locked(key, counter);
                    }
                    let version = self.versions[stretch].load(Acquire);
                    if version & 1 != 0 {
                        continue 'walk;
                    }
                    read[stretches] = (stretch, version);
                    stretches += 1;
                }
                let held = self.entries[index].key();
                if held == FREE {
                    break;
                }
                if held == key {
                    let proof = Entry::with_rest(key, self.entries[index].rest()).proof();
                    if proof.limit >= counter
                        && best.is_none_or(|known| proof.length < known.length)
                    {
                        best = Some(proof);
                    }
                }
            }
            // The walk's reads before the versions' second reading.
            fence(Acquire);
            let unchanged = read[..stretches]
                .iter()
                .all(|&(stretch, version)| self.versions[stretch].load(Relaxed) == version);
            if unchanged {
                return best;
            }
        }
    }

    /// `get` with the stretches it walks locked.
    #[cold]
    pub(super) fn read_locked(&self, key: u64, counter: u32) -> Option<Proof> {
        let start = self.start(key);
        let mut locks = Locks::new(self, start);
        let mut index = start;
        let mut best: Option<Proof> = None;
        loop {
            locks.reach(index);
            let held = self.entries[index].key();
            if held == FREE {
                return best;
            }
            if held == key {
                let proof = Entry::with_rest(key, self.entries[index].rest()).proof();
                if proof.limit >= counter && best.is_none_or(|known| proof.length < known.length) {
                    best = Some(proof);
                }
            }
            index = self.next(index);
        }
    }

    pub(super) fn insert(&self, entry: Entry) -> Inserted {
        let key = entry.key();
        // The run of taken slots from the key's place: a known proof as
        // good ends the search, ones the new proof beats give up their
        // slots.
        let mut index = self.start(key);
        let mut locks = Locks::new(self, index);
        let mut slot = None;
        loop {
            locks.reach(index);
            let held = self.entries[index].key();
            if held == FREE {
                break;
            }
            let mut replaced = held == REPLACED;
            if held == key {
                let known = Entry::with_rest(key, self.entries[index].rest());
                if known.length() <= entry.length() && known.limit() >= entry.limit() {
                    return Inserted::Known;
                }
                if known.length() >= entry.length() && known.limit() <= entry.limit() {
                    self.entries[index].store_key(REPLACED);
                    replaced = true;
                }
            }
            if replaced && slot.is_none() {
                slot = Some(index);
            }
            index = self.next(index);
        }
        // Else the free slot ending the run, while the table has room: a
        // tenth of it stays free, so runs end.
        let index = match slot {
            Some(slot) => slot,
            None if self.take() => index,
            None => return Inserted::Full,
        };
        self.entries[index].store(entry);
        Inserted::Written
    }

    /// Counts a new proof in, unless the table holds the most it takes:
    /// shared, by one atomic step, whose count before says whether it may.
    fn take(&self) -> bool {
        if self.shared() {
            let room = self.used.fetch_add(1, Relaxed) < self.most;
            if !room {
                self.used.fetch_sub(1, Relaxed);
            }
            return room;
        }
        let used = self.used.load(Relaxed);
        if used >= self.most {
            return false;
        }
        self.used.store(used + 1, Relaxed);
        true
    }

    /// Drops a position's proofs.
    pub fn remove(&self, hash: u64) {
        let key = key(hash);
        let mut index = self.start(key);
        let mut locks = Locks::new(self, index);
        loop {
            locks.reach(index);
            let held = self.entries[index].key();
            if held == FREE {
                return;
            }
            if held == key {
                self.entries[index].store_key(REPLACED);
            }
            index = self.next(index);
        }
    }
}

/// The largest power of two not above `n`, and 1 below it.
pub(super) fn prev_power_of_two(n: usize) -> usize {
    let n = n.max(1);
    1 << (usize::BITS - 1 - n.leading_zeros())
}

/// The stretches a change to the table has locked, from the one of its first
/// slot on; dropped, it unlocks them. Every change locks the contiguous
/// cyclic run of stretches its slots lie in — a run wraps the table's end,
/// so the runs wrap the stretches too. With one thread there are no
/// versions, and it locks nothing.
pub(super) struct Locks<'a> {
    proofs: &'a Proofs,
    /// The first slot's stretch, where the locked run starts.
    first: usize,
    /// How many stretches from `first` on (mod the count) are held.
    held: usize,
}

impl<'a> Locks<'a> {
    pub(super) fn new(proofs: &'a Proofs, slot: usize) -> Locks<'a> {
        let first = proofs.stretch_of(slot);
        Locks {
            proofs,
            first,
            held: 0,
        }
    }

    /// Locks every stretch up to the slot's on the cyclic run from `first`,
    /// before the slot is read; a stretch already held is never re-locked.
    #[inline(always)]
    pub(super) fn reach(&mut self, slot: usize) {
        if self.proofs.versions.is_empty() {
            return;
        }
        let count = self.proofs.versions.len();
        // The slot's stretch as its distance on the cyclic run from `first`.
        let want = (self.proofs.stretch_of(slot) + count - self.first) % count;
        while self.held <= want && self.held < count {
            lock(&self.proofs.versions[(self.first + self.held) % count]);
            self.held += 1;
        }
    }
}

impl Drop for Locks<'_> {
    fn drop(&mut self) {
        let count = self.proofs.versions.len();
        for held in 0..self.held {
            let version = &self.proofs.versions[(self.first + held) % count];
            // The changes before the version a lookup reads after its walk.
            version.store(version.load(Relaxed).wrapping_add(1), Release);
        }
    }
}

/// Takes a stretch's lock: an odd version, set before any change in it.
#[cold]
fn lock(version: &AtomicU32) {
    let mut tries = 0u32;
    loop {
        let even = version.load(Relaxed) & !1;
        if version
            .compare_exchange_weak(even, even.wrapping_add(1), Acquire, Relaxed)
            .is_ok()
        {
            break;
        }
        tries += 1;
        wait(tries);
    }
    // The odd version before the changes: a lookup that reads a change reads
    // it too, after its walk.
    fence(Release);
}

/// Waits before a thread's next try at a stretch another is changing: a
/// moment, and after many tries its turn, in case the other thread waits
/// for a core.
fn wait(tries: u32) {
    if tries.is_multiple_of(64) {
        std::thread::yield_now();
    } else if tries > 1 {
        std::hint::spin_loop();
    }
}
