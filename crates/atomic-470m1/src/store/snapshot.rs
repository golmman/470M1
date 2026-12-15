//! A read-only snapshot of a database's live facts, for warm lookups during
//! a search. It is sorted by `(key, length, limit, move)` and matches
//! `Store::get`: the shortest fact holding at the counter, ties by move bits.

use super::record::move_bits;
use super::{Fact, Store};

/// The live facts loaded when a database was opened, immutable for the run.
#[derive(Clone, Debug)]
pub struct Snapshot {
    facts: Vec<(u64, Fact)>,
}

impl Snapshot {
    /// Takes the live facts of `store` into a sorted immutable list.
    pub(crate) fn from_store(store: &Store) -> Snapshot {
        let mut facts = Vec::with_capacity(store.live_entries as usize);
        for (&key, entries) in &store.live {
            for &fact in entries {
                facts.push((key, fact));
            }
        }
        facts.sort_by_key(|(key, fact)| (*key, fact.length, fact.limit, move_bits(fact)));
        Snapshot { facts }
    }

    /// The number of live facts in the snapshot.
    pub fn entries(&self) -> u64 {
        self.facts.len() as u64
    }

    /// Whether the snapshot holds no facts.
    pub fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }

    /// The shortest live fact for `key` that holds at `counter` (or at ANY).
    pub fn get(&self, key: u64, counter: u32) -> Option<Fact> {
        let start = self.facts.partition_point(|&(k, _)| k < key);
        let end = self.facts.partition_point(|&(k, _)| k <= key);
        self.facts[start..end]
            .iter()
            .map(|&(_, fact)| fact)
            .filter(|fact| fact.limit >= counter)
            .min_by_key(|fact| (fact.length, move_bits(fact)))
    }
}
