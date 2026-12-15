//! The tables: keys and move limits, lookup and store, the filter and its
//! prefetch, `settle`, and the `--memory` split between table and proofs.
//!
//! A search may be limited to wins in at most so many attacker moves. Proofs
//! know their lengths, so one counts wherever it fits the moves left; the table
//! keeps what it learns apart for each number of moves left, since a position
//! refuted for lack of moves may be won with more.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, table access and
//! the memory split); see `PROVENANCE.md`.

use super::*;

/// Where the table keeps a position's plain moves together.
pub(super) const GROUP: u64 = 0x2545_f491_4f6c_dd1d;

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// Remembers a finished game that is not won, as a refutation: a won one
    /// is the defender mated, which `recomputed` finds again.
    pub(super) fn settle(&mut self, hash: u64, counter: u32, value: Value, work: u64) -> Value {
        if value.numbers.proof != 0 {
            self.store(hash, counter, value, work);
        }
        value
    }

    /// The attacker moves left `depth` plies from the root.
    pub(super) fn remaining(&self, depth: usize) -> u32 {
        match self.budget.most() {
            None => u32::MAX,
            Some(most) => {
                let made = (depth + usize::from(self.root_attacking)) / 2;
                most.saturating_sub(u32::try_from(made).unwrap_or(u32::MAX))
            }
        }
    }

    /// A position's key in the table with `remaining` attacker moves left:
    /// its hash, apart for each number of moves left under a limit.
    pub(super) fn key(&self, hash: u64, remaining: u32) -> u64 {
        match self.budget.most() {
            None => hash,
            Some(_) => hash ^ (u64::from(remaining) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15),
        }
    }

    /// Whether the proofs or the table may hold a child: its hash for the
    /// proofs, its key for the table.
    pub(super) fn seen(&self, hash: u64, key: u64) -> bool {
        self.table().may_hold(hash) || (key != hash && self.table().may_hold(key))
    }

    /// Starts loading what a child's scoring reads: its filter words while the
    /// filter is read, else its table cluster and proof slot at once.
    pub(super) fn prefetch_child(&self, hash: u64, remaining: u32, filtering: bool) {
        if filtering {
            self.prefetch_seen(hash, remaining);
        } else {
            self.table().prefetch(self.key(hash, remaining));
            self.proofs().prefetch(hash);
        }
    }

    /// Reads the filter's bit of every listed child, their words' loads under
    /// way, and starts the table reads of the children it may hold.
    pub(super) fn read_filter(&self, moves: &mut [(Move, Effect, bool)], remaining: u32) {
        for (_, effect, seen) in moves.iter_mut() {
            let key = self.key(effect.hash, remaining);
            *seen = self.seen(effect.hash, key);
            if *seen {
                self.table().prefetch(key);
                self.proofs().prefetch(effect.hash);
            }
        }
    }

    /// Starts loading the filter's words for a child: for its hash, and for
    /// its key under a limit on moves.
    fn prefetch_seen(&self, hash: u64, remaining: u32) {
        self.table().prefetch_filter(hash);
        let key = self.key(hash, remaining);
        if key != hash {
            self.table().prefetch_filter(key);
        }
    }

    /// The shortest proof of a position that holds at this counter, if it
    /// takes at most `remaining` attacker moves.
    pub(super) fn proof_within(&self, hash: u64, counter: u32, remaining: u32) -> Option<Proof> {
        self.proof_at(hash, counter)
            .filter(|proof| proof.length <= remaining)
    }

    /// What the table knows about a position at this counter on this line: a
    /// mate in one only where `mates` finds that its move mates.
    pub(super) fn lookup(
        &self,
        hash: u64,
        counter: u32,
        mates: impl FnOnce(Move) -> bool,
    ) -> Option<Value> {
        match self.table().get(hash)? {
            Known::Mate(bits) => mates(Move::from_proof_bits(bits)).then_some(Value::WON),
            Known::Open { proof, disproof } => Some(Value::open(Numbers { proof, disproof })),
            Known::Refuted { cycle, from } => {
                if counter < from {
                    return None;
                }
                let cycle = match cycle {
                    None => ANY_LINE,
                    Some(repeated) => self
                        .path
                        .iter()
                        .position(|&on_line| table::check(on_line) == repeated)?
                        as u32,
                };
                Some(Value {
                    numbers: LOST,
                    cycle,
                    fifty: from > 0,
                })
            }
        }
    }

    /// Stores a value with the work that found it, which decides how long
    /// the table keeps it. Out of line, with the table's `put` in it: the
    /// other way round costs the search's loops more instructions.
    #[inline(never)]
    pub(super) fn store(&mut self, hash: u64, counter: u32, value: Value, work: u64) {
        let known = if value.numbers.disproof != 0 {
            Known::Open {
                proof: value.numbers.proof,
                disproof: value.numbers.disproof,
            }
        } else {
            Known::Refuted {
                cycle: (value.cycle != ANY_LINE)
                    .then(|| table::check(self.path[value.cycle as usize])),
                from: if value.fifty { counter } else { 0 },
            }
        };
        self.table().put(hash, known, work);
        self.puts += usize::from(self.together);
        self.refresh_filter();
    }

    /// Rebuilds the table's filter once it is stale; together, the threads
    /// count their entries now and then, and `tick_together` rebuilds it or
    /// drops it.
    #[inline(always)]
    pub(super) fn refresh_filter(&mut self) {
        if !self.together && self.table().filter_is_stale() {
            self.table()
                .rebuild_filter(self.proofs().keys(), self.proofs().taken());
        }
    }

    /// The shortest proof of a position that holds at this counter, from
    /// the in-memory proof table first, then a warm lookup on a miss.
    pub(super) fn proof_at(&self, hash: u64, counter: u32) -> Option<Proof> {
        if self.table().may_hold(hash)
            && let Some(proof) = self.proofs().get(hash, counter)
        {
            return Some(proof);
        }
        self.sink.warm(hash, counter)
    }
}

/// The memo's automatic size: the proof share's surplus above the search's
/// budget, at most this many megabytes. The guide's kernels made the network
/// cheap enough that a larger memo's cache misses cost more than its saved
/// work (plan16: 32 MB reads 0.964 of 1 MB on four cells, identical trees).
pub const AUTO_MEMO_MB: usize = 1;

/// How `--memory` divides between the table and the proofs: the proofs get
/// what the search's budget needs (`proofs_needed`), up to three quarters,
/// and at least what is left after the table's largest power of two up to two
/// thirds; the table gets the rest. Proofs that fill stop a search, once their
/// mates in one are dropped, while a full table costs little. Each takes at
/// most `MOST_ONE` megabytes.
pub fn split(memory_mb: usize, needed_mb: usize) -> (usize, usize) {
    let table = match memory_mb.saturating_mul(2) / 3 {
        0 => 0,
        most => (1 << most.ilog2()).min(MOST_ONE),
    };
    let proofs = needed_mb
        .min(memory_mb - memory_mb / 4)
        .max(memory_mb - table)
        .min(MOST_ONE);
    ((memory_mb - proofs).min(MOST_ONE), proofs)
}

/// The proofs' megabytes a search's budget needs, the less of what its time
/// limit and its nodes need.
pub fn proofs_needed(seconds: Option<f64>, nodes: Option<u64>) -> usize {
    let for_time = seconds.map(|seconds| (seconds * PROOF_MB_A_SECOND).ceil() as usize);
    let for_nodes =
        nodes.map(|nodes| nodes.saturating_mul(PROOF_BYTES_A_NODE).div_ceil(1 << 20) as usize);
    match (for_nodes, for_time) {
        (Some(nodes), Some(time)) => nodes.min(time),
        (nodes, time) => nodes.or(time).unwrap_or(0),
    }
}

/// A search's memory as the three shares the process asks for: the table,
/// the proofs and the learned guide's memo. The memo never moves the table;
/// it comes out of the proof share, and an explicit `--memo` may cut that
/// share below `proofs_needed` for a bounded gate. The three sum to at most
/// `--memory`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryPlan {
    pub table_mb: usize,
    pub proofs_mb: usize,
    pub memo_mb: usize,
}

/// `split`, then the memo's share: 1 MB when the proof share has any surplus
/// above `needed_mb`, else 0; or the largest power of two not above an
/// explicit `--memo`.
pub fn plan(memory_mb: usize, needed_mb: usize, memo: Option<usize>) -> MemoryPlan {
    let (table_mb, proofs_mb) = split(memory_mb, needed_mb);
    let room = proofs_mb.saturating_sub(1);
    let memo_mb = match memo {
        None => super::memo::auto_mb(proofs_mb, needed_mb),
        Some(asked) => {
            let asked = asked.min(room);
            if asked == 0 {
                0
            } else {
                1usize << (usize::BITS - 1 - asked.leading_zeros())
            }
        }
    };
    MemoryPlan {
        table_mb,
        proofs_mb: proofs_mb - memo_mb,
        memo_mb,
    }
}

/// Proof memory a search may need for each second of its time limit and each
/// node of its budget, at 12 bytes a proof.
const PROOF_MB_A_SECOND: f64 = 1.5;
const PROOF_BYTES_A_NODE: u64 = 3;

/// The most megabytes one table may take: no allocation reaches `isize::MAX`
/// bytes, which on 32-bit targets such as WebAssembly is 2 GB.
const MOST_ONE: usize = isize::MAX as usize >> 20;

#[cfg(test)]
mod tests {
    use super::{MemoryPlan, plan, proofs_needed, split};

    fn plan_of(table_mb: usize, proofs_mb: usize, memo_mb: usize) -> MemoryPlan {
        MemoryPlan {
            table_mb,
            proofs_mb,
            memo_mb,
        }
    }

    #[test]
    fn the_auto_memo_keeps_the_proofs_supplied_and_the_total_within_memory() {
        let cases = [
            (192, proofs_needed(Some(10.0), None)),
            (192, proofs_needed(Some(30.0), None)),
            (192, proofs_needed(Some(60.0), None)),
            (192, 0),
            (64, 10),
            (16, 1),
        ];
        for (memory, needed) in cases {
            let planned = plan(memory, needed, None);
            assert!(
                planned.table_mb + planned.proofs_mb + planned.memo_mb <= memory,
                "{memory}/{needed}: {planned:?}"
            );
            assert!(
                planned.proofs_mb >= needed,
                "{memory}/{needed}: {planned:?}"
            );
        }
        // 10 s and 30 s leave a surplus, so the memo is 1 MB; 60 s needs it all.
        assert_eq!(plan(192, 15, None), plan_of(128, 63, 1));
        assert_eq!(plan(192, 45, None), plan_of(128, 63, 1));
        assert_eq!(plan(192, 90, None), plan_of(102, 90, 0));
        assert_eq!(plan(128, 15, None), plan_of(64, 63, 1));
        assert_eq!(plan(64, 10, None), plan_of(32, 31, 1));
        assert_eq!(plan(16, 1, None), plan_of(8, 7, 1));
        // A proof need beyond the memory leaves the table empty, and no value
        // panics or overflows the total.
        for (memory, needed) in [(128, 1000), (0, 0), (usize::MAX, 0)] {
            let planned = plan(memory, needed, None);
            assert!(
                planned.table_mb + planned.proofs_mb + planned.memo_mb <= memory,
                "{memory}/{needed}: {planned:?}"
            );
        }
    }

    #[test]
    fn an_explicit_memo_clamps_the_proof_share_and_keeps_the_total() {
        let off = plan(192, 90, Some(0));
        assert_eq!(off.memo_mb, 0);
        assert_eq!(off.table_mb + off.proofs_mb, 192);
        let on = plan(192, 90, Some(32));
        assert_eq!(on.memo_mb, 32);
        assert_eq!(on.table_mb + on.proofs_mb + on.memo_mb, 192);
        let clamped = plan(192, 90, Some(1_000));
        assert_eq!(clamped.table_mb + clamped.proofs_mb + clamped.memo_mb, 192);
        assert!(clamped.proofs_mb >= 1);
        // The auto path leaves the proof guarantee intact; the explicit one
        // is a gate and may trade it for a larger memo.
        assert!(plan(192, 90, None).proofs_mb >= 90);
    }

    #[test]
    fn threads_count_proofs_per_thread_and_keep_the_split() {
        // At most four threads at 10 s need no more than the proofs' own
        // share of 192 MB: the split and the 1 MB memo stay as one thread's.
        for threads in 1..=4 {
            let needed = proofs_needed(Some(10.0), None) * threads;
            assert_eq!(split(192, needed), (128, 64), "{threads}");
            assert_eq!(plan(192, needed, None), plan_of(128, 63, 1), "{threads}");
        }
        // The per-thread memo is the plan's share divided: 1 MB over four
        // threads is 256 KB each.
        for (threads, bytes) in [(1, 1 << 20), (2, 1 << 19), (4, 1 << 18)] {
            let mb = plan(192, proofs_needed(Some(10.0), None) * threads, None).memo_mb;
            assert_eq!(mb, 1);
            assert_eq!((mb << 20) / threads, bytes);
        }
    }

    #[test]
    fn split_is_unchanged() {
        assert_eq!(split(192, 15), (128, 64));
        assert_eq!(split(192, 90), (102, 90));
        assert_eq!(split(128, 15), (64, 64));
        assert_eq!(split(64, 10), (32, 32));
        assert_eq!(split(16, 1), (8, 8));
        assert_eq!(split(127, 10), (64, 63));
    }
}
