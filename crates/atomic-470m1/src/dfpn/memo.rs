//! The learned guide's position-pure memo: the network's value and the first
//! layer's dot for the model's arm, keyed by the position's full hash.
//!
//! The value and the dot depend only on the board and the side to move, so a
//! position expanded again reads them instead of transforming and running the
//! dense stacks a second time. The search's tree, numbers and proof bytes do
//! not see the memo: a hit returns what a fresh computation returns, to the
//! bit. The memo is a direct-mapped side table outside `--memory`'s table and
//! proof split; `memory::plan` gives it 1 MB when the proof share has a
//! surplus, else nothing.
//!
//! The accumulator is still followed on every expansion, because the line's
//! child accumulators are inherited from it. Only the transform-derived part
//! is cached.

use std::mem::size_of;

use super::memory::AUTO_MEMO_MB;
use crate::guide::Error;
use crate::guide::state::{Reader, Writer};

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
    /// A memo of at most `bytes`, rounded down to a power of two of
    /// entries; `None` for zero or when the memory cannot be had.
    pub fn new(bytes: usize) -> Option<Memo> {
        let bytes = bytes / size_of::<Entry>();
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

    /// The memo's actual size in bytes.
    pub fn bytes(&self) -> usize {
        self.entries.len() * size_of::<Entry>()
    }

    /// The memo's actual size in whole megabytes.
    pub fn mb(&self) -> usize {
        self.bytes() >> 20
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

impl Memo {
    /// Appends the memo's entries and counters for a checkpoint.
    pub(crate) fn save_state(&self, out: &mut Writer) {
        out.u64(self.entries.len() as u64);
        for entry in &self.entries {
            out.u64(entry.hash);
            out.i32(entry.value);
            out.f32(entry.dot);
        }
        out.u64(self.hits);
        out.u64(self.lookups);
    }

    /// Reads a memo saved by `save_state`.
    pub(crate) fn load_state(input: &mut Reader<'_>) -> Result<Memo, Error> {
        let count = input.u64()?;
        if count == 0 || count > (1u64 << 32) || !count.is_power_of_two() {
            return Err(Error::State(format!("memo entry count {count} is invalid")));
        }
        let count = count as usize;
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(count)
            .map_err(|_| Error::State("the memo state is too large to restore".into()))?;
        for _ in 0..count {
            entries.push(Entry {
                hash: input.u64()?,
                value: input.i32()?,
                dot: input.f32()?,
            });
        }
        let hits = input.u64()?;
        let lookups = input.u64()?;
        Ok(Memo {
            entries,
            mask: count - 1,
            hits,
            lookups,
        })
    }
}

/// The memo's auto size: 1 MB when the proof share has a surplus above what
/// the search's budget needs, else 0. A 1 MB memo keeps most of the hits in
/// cache; larger ones miss more than they save (plan16 census).
pub(super) fn auto_mb(proofs_mb: usize, needed_mb: usize) -> usize {
    if proofs_mb > needed_mb {
        AUTO_MEMO_MB
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::{Memo, auto_mb};

    #[test]
    fn an_exact_hash_hits_and_a_collision_does_not() {
        let mut memo = Memo::new(1 << 20).expect("1 MB");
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
        let mut memo = Memo::new(1 << 20).expect("1 MB");
        memo.insert(0, 9, 9.0);
        assert_eq!(memo.get(0), None);
        assert_eq!(memo.stats().hits, 0);
    }

    #[test]
    fn no_megabytes_is_no_memo() {
        assert!(Memo::new(0).is_none());
    }

    #[test]
    fn auto_uses_one_megabyte_when_the_proofs_have_a_surplus() {
        assert_eq!(auto_mb(64, 15), 1);
        assert_eq!(auto_mb(64, 45), 1);
        assert_eq!(auto_mb(90, 90), 0);
        assert_eq!(auto_mb(64, 0), 1);
        assert_eq!(auto_mb(1, 0), 1);
    }
}
