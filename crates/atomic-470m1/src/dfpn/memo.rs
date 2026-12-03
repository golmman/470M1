//! The learned guide's position-pure memo: the network's value and the first
//! layer's dot for the model's arm, keyed by the position's full hash.
//!
//! The value and the dot depend only on the board and the side to move, so a
//! position expanded again reads them instead of transforming and running the
//! dense stacks a second time. The search's tree, numbers and proof bytes do
//! not see the memo: a hit returns what a fresh computation returns, to the
//! bit. The memo is a direct-mapped side table outside `--memory`'s table and
//! proof split; `memory::plan` sizes it from the proof share's surplus.
//!
//! The accumulator is still followed on every expansion, because the line's
//! child accumulators are inherited from it. Only the transform-derived part
//! is cached.

use std::mem::size_of;

use super::memory::AUTO_MEMO_MB;

/// One position: its full hash, the network's value for the side to move and
/// the first layer's dot for the model's arm. 16 bytes; the empty slot's hash
/// is zero, and a position whose hash is zero is not cached.
#[derive(Clone, Copy, Default)]
struct Entry {
    hash: u64,
    value: i32,
    dot: f32,
}

const _: () = assert!(size_of::<Entry>() == 16);

/// What the memo saw, for `--json`: its actual megabytes, hits and lookups.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemoStats {
    pub mb: usize,
    pub hits: u64,
    pub lookups: u64,
}

/// A direct-mapped memo of a power of two of 16-byte entries.
pub struct Memo {
    entries: Vec<Entry>,
    mask: usize,
    hits: u64,
    lookups: u64,
}

impl Memo {
    /// A memo of at most `megabytes`, rounded down to a power of two of
    /// entries; `None` for zero or when the memory cannot be had.
    pub fn new(megabytes: usize) -> Option<Memo> {
        let bytes = megabytes.checked_mul(1 << 20)? / size_of::<Entry>();
        if bytes == 0 {
            return None;
        }
        let entries = 1usize << (usize::BITS - 1 - bytes.leading_zeros());
        let mut entries_vec = Vec::new();
        entries_vec.try_reserve_exact(entries).ok()?;
        entries_vec.resize(entries, Entry::default());
        Some(Memo {
            entries: entries_vec,
            mask: entries - 1,
            hits: 0,
            lookups: 0,
        })
    }

    /// The memo's actual size in whole megabytes.
    pub fn mb(&self) -> usize {
        (self.entries.len() * size_of::<Entry>()) >> 20
    }

    /// A position's cached value and dot, counting the lookup.
    #[inline]
    pub fn get(&mut self, hash: u64) -> Option<(i32, f32)> {
        self.lookups += 1;
        if hash == 0 {
            return None;
        }
        let entry = self.entries[(hash as usize) & self.mask];
        if entry.hash == hash {
            self.hits += 1;
            Some((entry.value, entry.dot))
        } else {
            None
        }
    }

    /// Keeps a position's value and dot, over whatever slot it maps to.
    #[inline]
    pub fn insert(&mut self, hash: u64, value: i32, dot: f32) {
        if hash == 0 {
            return;
        }
        self.entries[(hash as usize) & self.mask] = Entry { hash, value, dot };
    }

    /// The counters for `--json`.
    pub fn stats(&self) -> MemoStats {
        MemoStats {
            mb: self.mb(),
            hits: self.hits,
            lookups: self.lookups,
        }
    }
}

/// The memo's auto size: the proof share's surplus above what the search's
/// budget needs, at most [`AUTO_MEMO_MB`].
pub(super) fn auto_mb(proofs_mb: usize, needed_mb: usize) -> usize {
    let surplus = proofs_mb.saturating_sub(needed_mb).min(AUTO_MEMO_MB);
    // `Memo` keeps a power of two of entries, so subtract only what it takes.
    if surplus == 0 {
        0
    } else {
        1usize << (usize::BITS - 1 - surplus.leading_zeros())
    }
}

#[cfg(test)]
mod tests {
    use super::{Memo, auto_mb};

    #[test]
    fn an_exact_hash_hits_and_a_collision_does_not() {
        let mut memo = Memo::new(1).expect("1 MB");
        assert_eq!(memo.mb(), 1);
        memo.insert(0x1234, 7, 1.5);
        assert_eq!(memo.get(0x1234), Some((7, 1.5)));
        // The same slot, another hash: a miss, never the neighbour's value.
        assert_eq!(memo.get(0x1234 + memo.mask as u64 + 1), None);
        assert_eq!(memo.stats().lookups, 2);
        assert_eq!(memo.stats().hits, 1);
    }

    #[test]
    fn zero_is_the_empty_sentinel() {
        let mut memo = Memo::new(1).expect("1 MB");
        memo.insert(0, 9, 9.0);
        assert_eq!(memo.get(0), None);
        assert_eq!(memo.stats().hits, 0);
    }

    #[test]
    fn no_megabytes_is_no_memo() {
        assert!(Memo::new(0).is_none());
    }

    #[test]
    fn auto_uses_the_surplus_up_to_the_cap() {
        assert_eq!(auto_mb(64, 15), 32);
        assert_eq!(auto_mb(64, 45), 16);
        assert_eq!(auto_mb(90, 90), 0);
        assert_eq!(auto_mb(64, 0), 32);
    }
}
