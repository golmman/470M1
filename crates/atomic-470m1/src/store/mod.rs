//! The durable proof database's core: the proofdb v1 on-disk format, a
//! loaded live fact map with idempotent dominance-aware `add` and `get`,
//! frame commits, deterministic compaction and stats.
//!
//! This layer owns `Fact` (a full-key proof entry independent of the search
//! table) and depends only on the rules layer's `Move`, not on search.

mod batch;
mod compact;
mod coordinator;
#[cfg(test)]
mod crash_tests;
pub(crate) mod crc;
mod error;
mod frame;
mod record;
mod snapshot;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::Path;

use crate::board::Move;

pub use coordinator::{BATCH_RECORDS, BATCH_WAIT, Coordinator, Live, Opened, Report};
pub use error::{Error, IoOp};
pub use snapshot::Snapshot;

/// The proofdb file format version this module reads and writes.
pub const VERSION: u16 = 1;
/// A fact's length limit in attacker moves.
pub const MAX_LENGTH: u32 = 1023;
/// The largest concrete 50-move counter a fact may carry.
pub const MAX_LIMIT: u32 = 99;
/// The limit value meaning the fact holds at every counter; on disk it is
/// encoded as the byte 255.
pub const ANY: u32 = u32::MAX;
/// The dead-record floor of the automatic compaction trigger, reported by
/// stats and not enforced here.
const COMPACTION_DEAD_FLOOR: u64 = 4096;

/// One proven position's proof fact: its winning move where the attacker is
/// to move (`None` for a defender position), its length in attacker moves
/// and the highest 50-move counter it holds at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fact {
    pub m: Option<Move>,
    pub length: u32,
    pub limit: u32,
}

/// What compaction removed and rewrote.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CompactReport {
    pub entries: u64,
    pub records_before: u64,
    pub records_after: u64,
    pub dead_dropped: u64,
    pub bytes_before: u64,
    pub bytes_after: u64,
}

/// Whether a loaded database passed every integrity check.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Health {
    Ok,
}

/// Counts and ranges over the database, for the `db` surface and the
/// coordinator. `records` includes pending (not yet committed) records and
/// `bytes` is the committed on-disk file size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stats {
    pub version: u16,
    pub entries: u64,
    pub records: u64,
    pub dead_records: u64,
    pub live_keys: u64,
    pub frames: u64,
    pub bytes: u64,
    pub length_min: Option<u32>,
    pub length_max: Option<u32>,
    pub limit_min: Option<u32>,
    pub limit_max: Option<u32>,
    pub any: u64,
    pub health: Health,
    pub ignored_tail_bytes: u64,
    /// Whether `dead_records >= entries && dead_records >= 4096`; reported,
    /// never enforced by the store.
    pub compaction_due: bool,
}

/// A single-owner handle to one proofdb file.
#[derive(Debug)]
pub struct Store {
    path: std::path::PathBuf,
    /// Live facts per key; dominance keeps at most one per length/limit trade.
    live: HashMap<u64, Vec<Fact>>,
    live_entries: u64,
    /// All records represented, committed plus pending.
    records: u64,
    /// Frames in the committed file.
    frames: u64,
    /// Bytes in the committed file, including any ignored tail.
    bytes: u64,
    ignored_tail_bytes: u64,
    /// Records accepted since the last commit, in acceptance order.
    pending: Vec<(u64, Fact)>,
    temp_counter: u64,
}

impl Store {
    /// Opens a database at `path`. A missing path opens as an empty database
    /// without creating a file; the first commit writes the header and first
    /// frame. An existing file's header, complete frames and records are
    /// checked; a truncated tail is ignored and counted.
    pub fn open(path: impl AsRef<Path>) -> Result<Store, Error> {
        let path = path.as_ref().to_path_buf();
        let mut store = Store {
            path,
            live: HashMap::new(),
            live_entries: 0,
            records: 0,
            frames: 0,
            bytes: 0,
            ignored_tail_bytes: 0,
            pending: Vec::new(),
            temp_counter: 0,
        };
        if let Some(loaded) = frame::load(&store.path)? {
            let frame::Loaded {
                records,
                frames,
                bytes,
                ignored_tail_bytes,
            } = loaded;
            store.frames = frames;
            store.bytes = bytes;
            store.ignored_tail_bytes = ignored_tail_bytes;
            store.records = records.len() as u64;
            for (key, fact) in records {
                let _ = store.insert_live(key, fact);
            }
        }
        Ok(store)
    }

    /// A read-only snapshot of the valid committed facts in `path` up to
    /// exactly `prefix_bytes`; zero is the empty snapshot.
    pub fn snapshot_prefix(path: &Path, prefix_bytes: u64) -> Result<Snapshot, Error> {
        let mut store = Store {
            path: path.to_path_buf(),
            live: HashMap::new(),
            live_entries: 0,
            records: 0,
            frames: 0,
            bytes: 0,
            ignored_tail_bytes: 0,
            pending: Vec::new(),
            temp_counter: 0,
        };
        if prefix_bytes > 0 {
            let loaded = frame::load_prefix(path, prefix_bytes)?;
            for (key, fact) in loaded.records {
                let _ = store.insert_live(key, fact);
            }
        }
        Ok(Snapshot::from_store(&store))
    }

    /// The database's path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The shortest live fact for `key` that holds at `counter` (or at ANY).
    pub fn get(&self, key: u64, counter: u32) -> Option<Fact> {
        let facts = self.live.get(&key)?;
        facts
            .iter()
            .copied()
            .filter(|fact| fact.limit >= counter)
            .min_by_key(|fact| (fact.length, record::move_bits(fact)))
    }

    /// Adds a fact for `key` unless a stored fact dominates it. Returns
    /// `true` when the fact becomes live and queues one record; `false` when
    /// a stored fact is as short and holds as far (idempotent, nothing
    /// queued). Dominated stored facts become dead but stay on disk until
    /// compaction.
    pub fn add(&mut self, key: u64, fact: Fact) -> Result<bool, Error> {
        record::validate_fact(key, &fact, &self.path)?;
        if !self.insert_live(key, fact) {
            return Ok(false);
        }
        self.records += 1;
        self.pending.push((key, fact));
        Ok(true)
    }

    /// Drains pending records as one frame, appending it after the valid
    /// prefix (dropping any ignored tail) and syncing before success. A
    /// failed write or sync leaves earlier frames intact and keeps pending
    /// records for a retry.
    pub fn commit(&mut self) -> Result<(), Error> {
        if self.pending.is_empty() {
            return Ok(());
        }
        let bytes = frame::encode_frame(&self.pending, &self.path)?;
        let new_file = self.bytes == 0;
        let base_len = self.bytes - self.ignored_tail_bytes;
        let new_len = frame::append(&self.path, base_len, new_file, &bytes)?;
        self.bytes = new_len;
        self.ignored_tail_bytes = 0;
        self.frames += 1;
        self.pending.clear();
        Ok(())
    }

    /// Committed live entries and file bytes, without scanning the live map.
    fn committed_counts(&self) -> (u64, u64) {
        (self.live_entries, self.bytes)
    }

    /// Current counts, ranges, health and compaction trigger report.
    pub fn stats(&self) -> Stats {
        let mut length_min: Option<u32> = None;
        let mut length_max: Option<u32> = None;
        let mut limit_min: Option<u32> = None;
        let mut limit_max: Option<u32> = None;
        let mut any = 0u64;
        for facts in self.live.values() {
            for fact in facts {
                length_min = Some(length_min.map_or(fact.length, |v| v.min(fact.length)));
                length_max = Some(length_max.map_or(fact.length, |v| v.max(fact.length)));
                limit_min = Some(limit_min.map_or(fact.limit, |v| v.min(fact.limit)));
                limit_max = Some(limit_max.map_or(fact.limit, |v| v.max(fact.limit)));
                if fact.limit == ANY {
                    any += 1;
                }
            }
        }
        let entries = self.live_entries;
        let dead_records = self.records.saturating_sub(entries);
        Stats {
            version: VERSION,
            entries,
            records: self.records,
            dead_records,
            live_keys: self.live.len() as u64,
            frames: self.frames,
            bytes: self.bytes,
            length_min,
            length_max,
            limit_min,
            limit_max,
            any,
            health: Health::Ok,
            ignored_tail_bytes: self.ignored_tail_bytes,
            compaction_due: dead_records >= entries && dead_records >= COMPACTION_DEAD_FLOOR,
        }
    }

    /// Applies the dominance rule to the live map and returns whether the
    /// fact became live.
    fn insert_live(&mut self, key: u64, fact: Fact) -> bool {
        if let Some(facts) = self.live.get(&key)
            && facts
                .iter()
                .any(|known| known.length <= fact.length && known.limit >= fact.limit)
        {
            return false;
        }
        let removed = match self.live.get_mut(&key) {
            Some(facts) => {
                let before = facts.len();
                facts.retain(|known| !(known.length >= fact.length && known.limit <= fact.limit));
                let removed = before - facts.len();
                facts.push(fact);
                removed
            }
            None => {
                self.live.insert(key, vec![fact]);
                0
            }
        };
        self.live_entries = self.live_entries.saturating_sub(removed as u64) + 1;
        true
    }
}
