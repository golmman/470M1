//! A proof as the table keeps it: the `Proof` value, the packed 12-byte
//! `Entry` and the `Slot` that holds one, as three atomic words when threads
//! share the table.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/proofs.rs`); the
//! three-word slot is provari `v0.5.0` (`src/proofs.rs`) reshaped onto this
//! 12-byte entry. See `PROVENANCE.md`.

use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering::Relaxed;

use crate::board::Move;

/// A proven position's winning move where the attacker is to move, its
/// length in attacker moves, and the highest 50-move counter it holds at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Proof {
    pub m: Option<Move>,
    pub length: u32,
    pub limit: u32,
}

/// A proof as the table keeps it, in 12 bytes: the key, then in 32 bits the
/// winning move in 15 (0 for none, as no move goes from a square to itself),
/// the length in 10 and the limit in 7: a counter up to `LAST`, `MATE` for a
/// mate in one, which holds up to `LAST`, or `ANY` for any.
#[derive(Clone, Copy, Default)]
pub(super) struct Entry {
    key: u64,
    rest: u32,
}

const MOVE_BITS: u32 = 15;
const LENGTH_BITS: u32 = 10;
const LAST: u32 = 99;
const MATE: u32 = 100;
const ANY: u32 = 127;

/// The key of a free slot, and of a slot whose proof a better one replaced;
/// positions with those keys are kept under others.
pub(super) const FREE: u64 = 0;
pub(super) const REPLACED: u64 = u64::MAX;

/// A slot: one entry as three atomic words, the key's low and high halves
/// and the rest, so that readers and writers never tear a word. Reads and
/// writes of different words can interleave; the stretch versions
/// (`super::Locks`) tell a reader that the entry it read is whole.
#[derive(Default)]
#[repr(C, align(4))]
pub(super) struct Slot {
    words: [AtomicU32; 3],
}

// SAFETY: three atomic integers, which default to zero: the free-slot key.
unsafe impl crate::table::Zeroed for Slot {}

const _: () = assert!(size_of::<Slot>() == 12);

impl Slot {
    /// The entry held, its words read one by one.
    pub(super) fn load(&self) -> Entry {
        Entry {
            key: u64::from(self.words[0].load(Relaxed))
                | u64::from(self.words[1].load(Relaxed)) << 32,
            rest: self.words[2].load(Relaxed),
        }
    }

    /// Writes an entry, the rest before the key's halves: a reader that sees
    /// the new key sees the rest already stored (under the stretch versions,
    /// a torn read is caught anyway).
    pub(super) fn store(&self, entry: Entry) {
        self.words[2].store(entry.rest, Relaxed);
        self.words[0].store(entry.key as u32, Relaxed);
        self.words[1].store((entry.key >> 32) as u32, Relaxed);
    }

    /// The key words alone: walks read `rest` only for a matching key.
    pub(super) fn key(&self) -> u64 {
        u64::from(self.words[0].load(Relaxed)) | u64::from(self.words[1].load(Relaxed)) << 32
    }

    /// The rest word alone, for a key that matched.
    pub(super) fn rest(&self) -> u32 {
        self.words[2].load(Relaxed)
    }

    /// Writes only a key: `FREE` or `REPLACED`, whose `rest` is never read.
    pub(super) fn store_key(&self, key: u64) {
        self.words[0].store(key as u32, Relaxed);
        self.words[1].store((key >> 32) as u32, Relaxed);
    }

    /// Writes an entry from its key and rest words, for a checkpoint restore.
    pub(super) fn store_parts(&self, key: u64, rest: u32) {
        self.words[2].store(rest, Relaxed);
        self.words[0].store(key as u32, Relaxed);
        self.words[1].store((key >> 32) as u32, Relaxed);
    }
}

impl Entry {
    pub(super) fn new(key: u64, proof: Proof, mate: bool) -> Entry {
        debug_assert!(proof.limit <= LAST || proof.limit == u32::MAX);
        debug_assert!(!mate || (proof.length == 1 && proof.limit == LAST));
        debug_assert_ne!(proof.m, Some(Move::default()));
        assert!(
            proof.length < 1 << LENGTH_BITS,
            "a proof fits in 1,023 moves"
        );
        let m = u32::from(proof.m.map_or(0, Move::proof_bits));
        debug_assert!(m < 1 << MOVE_BITS);
        let limit = if mate { MATE } else { proof.limit.min(ANY) };
        Entry {
            key,
            rest: m | proof.length << MOVE_BITS | limit << (MOVE_BITS + LENGTH_BITS),
        }
    }

    pub(super) fn key(&self) -> u64 {
        self.key
    }

    /// The entry `key` with this slot's `rest` word.
    pub(super) fn with_rest(key: u64, rest: u32) -> Entry {
        Entry { key, rest }
    }

    pub(super) fn length(&self) -> u32 {
        let rest = self.rest;
        (rest >> MOVE_BITS) & ((1 << LENGTH_BITS) - 1)
    }

    /// The highest counter the proof holds at, `ANY` above every counter.
    pub(super) fn limit(&self) -> u32 {
        match self.kept_limit() {
            MATE => LAST,
            limit => limit,
        }
    }

    /// Whether the proof is a mate in one, which `drop_mates` drops.
    pub(super) fn mate(&self) -> bool {
        self.kept_limit() == MATE
    }

    /// The limit's bits, `MATE` for a mate in one.
    fn kept_limit(&self) -> u32 {
        let rest = self.rest;
        rest >> (MOVE_BITS + LENGTH_BITS)
    }

    pub(super) fn proof(&self) -> Proof {
        let rest = self.rest;
        let m = (rest & ((1 << MOVE_BITS) - 1)) as u16;
        Proof {
            m: (m != 0).then(|| Move::from_proof_bits(m)),
            length: self.length(),
            limit: match self.limit() {
                ANY => u32::MAX,
                limit => limit,
            },
        }
    }
}

/// A position's key: `hash`, with `FREE` and `REPLACED` kept for the table.
pub(super) fn key(hash: u64) -> u64 {
    match hash {
        FREE => 1,
        REPLACED => REPLACED - 1,
        hash => hash,
    }
}
