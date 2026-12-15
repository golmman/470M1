//! Crash-safety tests for the proofdb store (compiled only under
//! #[cfg(test)] by `mod.rs`): a deterministic truncation and bitflip matrix,
//! record-field corruptions with valid checksums, the first-create directory
//! sync, and a bounded killed-process harness.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use super::crc::crc32c;
use super::error::Error;
use super::frame::{self, HEADER_LEN, encode_header};
use super::record::RECORD_LEN;
use super::{ANY, Fact, Store};
use crate::board::Move;

static NEXT_DIR: AtomicU64 = AtomicU64::new(1);

const SINGLE_FRAME_CUTS: usize = 65;
const MULTI_FRAME_CUTS: usize = 117;
const RAW_BITFLIPS: usize = 928;
const RECOMPUTED_BITFLIPS: usize = 640;
const FIELD_CORRUPTIONS: usize = 14;
const KILL_COMMIT_TRIALS: usize = 8;
const KILL_COMPACT_TRIALS: usize = 8;
const CHILD_COMMIT_RECORDS: usize = 8192;
const CHILD_KEYS_BASE: u64 = 10_000_000;
const REPAIR_KEY: u64 = 0xABCD_EF01;
const COMPACT_LIVE_KEYS: u64 = 20_000;
const PREFIX: [(u64, u32, u32); 3] = [(11, 1, 0), (12, 2, 10), (13, 3, 99)];
const SIBLING_PVR: &[u8] =
    include_bytes!("../../../../docs/plans/proofdb/measurements/plan1/proofs/18985b7b1ff9.pvr");

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> TempDir {
        let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("470m1-crash-{}-{label}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        TempDir { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    TruncatedHeader,
    InvalidMagic,
    UnsupportedFileVersion,
    InvalidHeaderReserved,
    BadFrameLength,
    FrameChecksum,
    RecordChecksum,
    UnsupportedRecordVersion,
    InvalidRecordReserved,
    InvalidRecordMove,
    InvalidRecordLength,
    InvalidRecordLimit,
}

fn assert_typed(error: &Error, path: &Path, kind: Kind, offset: u64) {
    let (actual, actual_offset, actual_path) = match error {
        Error::TruncatedHeader { path, .. } => (Kind::TruncatedHeader, 0, path),
        Error::InvalidMagic { path } => (Kind::InvalidMagic, 0, path),
        Error::UnsupportedFileVersion { path, .. } => (Kind::UnsupportedFileVersion, 8, path),
        Error::InvalidHeaderReserved { path, .. } => (Kind::InvalidHeaderReserved, 10, path),
        Error::BadFrameLength { path, offset, .. } => (Kind::BadFrameLength, *offset, path),
        Error::FrameChecksum { path, offset, .. } => (Kind::FrameChecksum, *offset, path),
        Error::RecordChecksum { path, offset, .. } => (Kind::RecordChecksum, *offset, path),
        Error::UnsupportedRecordVersion { path, offset, .. } => {
            (Kind::UnsupportedRecordVersion, *offset, path)
        }
        Error::InvalidRecordReserved { path, offset, .. } => {
            (Kind::InvalidRecordReserved, *offset, path)
        }
        Error::InvalidRecordMove { path, offset, .. } => (Kind::InvalidRecordMove, *offset, path),
        Error::InvalidRecordLength { path, offset, .. } => {
            (Kind::InvalidRecordLength, *offset, path)
        }
        Error::InvalidRecordLimit { path, offset, .. } => (Kind::InvalidRecordLimit, *offset, path),
        other => panic!("unexpected error kind {other:?}"),
    };
    let text = error.to_string();
    assert_eq!(actual, kind, "wrong error kind: {text}");
    assert_eq!(actual_offset, offset, "wrong error offset: {text}");
    assert_eq!(actual_path.as_path(), path, "wrong error path: {text}");
    assert!(text.contains(&format!("at offset {offset}")), "{text}");
    assert!(
        text.contains("restore the file from a backup") || text.contains("upgrade 470MI"),
        "missing remedy in: {text}"
    );
}

fn fact(length: u32, limit: u32) -> Fact {
    Fact {
        m: None,
        length,
        limit,
    }
}

fn moved(bits: u16, length: u32, limit: u32) -> Fact {
    let verify = Move::from_proof_bits(bits);
    assert_eq!(verify.proof_bits(), bits);
    Fact {
        m: Some(verify),
        length,
        limit,
    }
}

fn raw_record(
    key: u64,
    move_bits: u16,
    length: u16,
    limit: u8,
    version: u8,
    reserved: u16,
) -> [u8; RECORD_LEN] {
    let mut out = [0u8; RECORD_LEN];
    out[0..8].copy_from_slice(&key.to_le_bytes());
    out[8..10].copy_from_slice(&move_bits.to_le_bytes());
    out[10..12].copy_from_slice(&length.to_le_bytes());
    out[12] = limit;
    out[13] = version;
    out[14..16].copy_from_slice(&reserved.to_le_bytes());
    let checksum = crc32c(&out[..16]);
    out[16..20].copy_from_slice(&checksum.to_le_bytes());
    out
}

fn raw_frame(records: &[[u8; RECORD_LEN]]) -> Vec<u8> {
    let payload = records.len() * RECORD_LEN;
    let mut out = Vec::new();
    out.extend_from_slice(&(records.len() as u32).to_le_bytes());
    out.extend_from_slice(&(payload as u32).to_le_bytes());
    for record in records {
        out.extend_from_slice(record);
    }
    let checksum = crc32c(&out);
    out.extend_from_slice(&checksum.to_le_bytes());
    out
}

fn raw_file(frames: &[Vec<u8>]) -> Vec<u8> {
    let mut out = encode_header().to_vec();
    for frame in frames {
        out.extend_from_slice(frame);
    }
    out
}

const BITS_A: u16 = 0x36ca;

fn frame_facts() -> Vec<(u64, Fact)> {
    vec![
        (0x1111_2222_3333_4444, moved(BITS_A, 5, 40)),
        (2, fact(0, ANY)),
        (3, moved(0x0001, 1023, 99)),
        (4, fact(7, 50)),
    ]
}

fn frame_bytes() -> [Vec<u8>; 2] {
    let f1 = raw_frame(&[
        raw_record(0x1111_2222_3333_4444, BITS_A, 5, 40, 1, 0),
        raw_record(2, 0, 0, 255, 1, 0),
    ]);
    let f2 = raw_frame(&[
        raw_record(3, 0x0001, 1023, 99, 1, 0),
        raw_record(4, 0, 7, 50, 1, 0),
    ]);
    [f1, f2]
}

fn assert_facts(store: &Store, expected: &[(u64, Fact)]) {
    let stats = store.stats();
    assert_eq!(stats.entries, expected.len() as u64);
    for &(key, value) in expected {
        assert_eq!(store.get(key, 0), Some(value), "wrong fact for key {key}");
    }
}

fn assert_no_extra_keys(store: &Store, expected: &[(u64, Fact)]) {
    let mut keys: Vec<u64> = store.live.keys().copied().collect();
    keys.sort_unstable();
    let mut expected_keys: Vec<u64> = expected.iter().map(|&(key, _)| key).collect();
    expected_keys.sort_unstable();
    assert_eq!(keys, expected_keys);
}

fn cut_expectation(
    cut: usize,
    frame_ends: &[usize],
    facts: &[(u64, Fact)],
) -> Option<(Vec<(u64, Fact)>, u64)> {
    let mut end = HEADER_LEN;
    let mut prefix_len = 0usize;
    for &frame_end in frame_ends {
        if cut >= frame_end {
            end = frame_end;
            prefix_len += 2;
        } else if cut > end {
            return Some((facts[..prefix_len].to_vec(), (cut - end) as u64));
        } else {
            return Some((facts[..prefix_len].to_vec(), 0));
        }
    }
    if cut == end {
        return None;
    }
    Some((facts[..prefix_len].to_vec(), (cut - end) as u64))
}

fn run_cuts(label: &str, bytes: &[u8], frame_ends: &[usize], facts: &[(u64, Fact)], cuts: usize) {
    assert_eq!(frame_ends.len() * 2, facts.len());
    let dir = TempDir::new(label);
    let path = dir.join("db.proofdb");
    assert_eq!(bytes.len() + 1, cuts);
    for cut in 0..=bytes.len() {
        let original = bytes[..cut].to_vec();
        fs::write(&path, &original).unwrap();
        if cut < HEADER_LEN {
            match Store::open(&path) {
                Err(error) => assert_typed(&error, &path, Kind::TruncatedHeader, 0),
                Ok(_) => panic!("{label}: cut {cut} should be TruncatedHeader"),
            }
            assert_eq!(fs::read(&path).unwrap(), original, "{label}: cut {cut}");
            continue;
        }
        let expected = match cut_expectation(cut, frame_ends, facts) {
            None => (facts.to_vec(), 0u64),
            Some(pair) => pair,
        };
        let store = Store::open(&path).unwrap();
        assert_eq!(
            store.stats().ignored_tail_bytes,
            expected.1,
            "{label}: cut {cut} ignored tail"
        );
        assert_facts(&store, &expected.0);
        assert_no_extra_keys(&store, &expected.0);
        drop(store);
        assert_eq!(fs::read(&path).unwrap(), original, "{label}: cut {cut}");
        let ignored = expected.1;
        if ignored == 0 {
            continue;
        }
        let mut store = Store::open(&path).unwrap();
        assert!(store.add(REPAIR_KEY, fact(11, 11)).unwrap());
        store.commit().unwrap();
        let repaired = Store::open(&path).unwrap();
        assert_eq!(repaired.stats().ignored_tail_bytes, 0, "{label}: cut {cut}");
        let mut all = expected.0.clone();
        all.push((REPAIR_KEY, fact(11, 11)));
        assert_facts(&repaired, &all);
        assert_no_extra_keys(&repaired, &all);
    }
}

#[test]
fn recovery_matrix_covers_every_cut_and_repairs_tails() {
    let frames = frame_bytes();
    let facts = frame_facts();
    let single = raw_file(&frames[..1]);
    run_cuts(
        "single",
        &single,
        &[HEADER_LEN + frames[0].len()],
        &facts[..2],
        SINGLE_FRAME_CUTS,
    );
    let multi = raw_file(&frames);
    let end1 = HEADER_LEN + frames[0].len();
    let end2 = end1 + frames[1].len();
    run_cuts("multi", &multi, &[end1, end2], &facts, MULTI_FRAME_CUTS);
    assert_eq!(single.len() + 1, SINGLE_FRAME_CUTS);
    assert_eq!(multi.len() + 1, MULTI_FRAME_CUTS);
}

#[test]
fn trailing_garbage_shorter_than_a_frame_header_is_ignored() {
    let frames = frame_bytes();
    let mut bytes = raw_file(&frames);
    let base = bytes.len();
    bytes.extend_from_slice(&[0xde, 0xad, 0xbe, 0xef, 0x00]);
    let dir = TempDir::new("garbage");
    let path = dir.join("db.proofdb");
    fs::write(&path, &bytes).unwrap();
    let store = Store::open(&path).unwrap();
    assert_eq!(store.stats().ignored_tail_bytes, 5);
    let facts = frame_facts();
    assert_facts(&store, &facts);
    assert_no_extra_keys(&store, &facts);
    drop(store);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(REPAIR_KEY, fact(11, 11)).unwrap());
    store.commit().unwrap();
    let repaired = Store::open(&path).unwrap();
    assert_eq!(repaired.stats().ignored_tail_bytes, 0);
    assert_eq!(repaired.stats().bytes, (base + 8 + RECORD_LEN + 4) as u64);
    let mut all = facts;
    all.push((REPAIR_KEY, fact(11, 11)));
    assert_facts(&repaired, &all);
    assert_no_extra_keys(&repaired, &all);
}

fn raw_flip_expectation(index: usize, end1: usize, end2: usize) -> (Kind, u64) {
    if index < 8 {
        (Kind::InvalidMagic, 0)
    } else if index < 10 {
        (Kind::UnsupportedFileVersion, 8)
    } else if index < 12 {
        (Kind::InvalidHeaderReserved, 10)
    } else if index < HEADER_LEN + 8 {
        (Kind::BadFrameLength, HEADER_LEN as u64)
    } else if index < end1 {
        (Kind::FrameChecksum, HEADER_LEN as u64)
    } else if index < end1 + 8 {
        (Kind::BadFrameLength, end1 as u64)
    } else if index < end2 {
        (Kind::FrameChecksum, end1 as u64)
    } else {
        panic!("index {index} outside fixture");
    }
}

#[test]
fn bitflip_matrix_rejects_every_flip_without_wrong_facts() {
    let frames = frame_bytes();
    let bytes = raw_file(&frames);
    let facts = frame_facts();
    let end1 = HEADER_LEN + frames[0].len();
    let end2 = end1 + frames[1].len();
    let dir = TempDir::new("bitflip");
    let path = dir.join("db.proofdb");
    let mut flips = 0usize;
    for index in 0..bytes.len() {
        for bit in 0..8u32 {
            flips += 1;
            let mut mutated = bytes.clone();
            mutated[index] ^= 1 << bit;
            fs::write(&path, &mutated).unwrap();
            let (kind, offset) = raw_flip_expectation(index, end1, end2);
            match Store::open(&path) {
                Err(error) => assert_typed(&error, &path, kind, offset),
                Ok(store) => {
                    let ignored = store.stats().ignored_tail_bytes;
                    assert!(ignored > 0, "flip {index}:{bit} silently accepted");
                    let entries = store.stats().entries as usize;
                    assert_eq!(entries % 2, 0, "flip {index}:{bit} left a partial frame");
                    assert_facts(&store, &facts[..entries]);
                    for &(key, _) in &facts[entries..] {
                        assert!(store.get(key, 0).is_none());
                    }
                }
            }
            assert_eq!(fs::read(&path).unwrap(), mutated, "flip {index}:{bit}");
        }
    }
    assert_eq!(flips, RAW_BITFLIPS);

    let record_ranges = [
        (HEADER_LEN + 8, HEADER_LEN + 8 + RECORD_LEN),
        (HEADER_LEN + 8 + RECORD_LEN, end1 - 4),
        (end1 + 8, end1 + 8 + RECORD_LEN),
        (end1 + 8 + RECORD_LEN, end2 - 4),
    ];
    let mut recomputed = 0usize;
    for &(start, stop) in &record_ranges {
        let frame_start = if start < end1 { HEADER_LEN } else { end1 };
        let frame_end = if start < end1 { end1 } else { end2 };
        for index in start..stop {
            for bit in 0..8u32 {
                recomputed += 1;
                let mut mutated = bytes.clone();
                mutated[index] ^= 1 << bit;
                let payload_end = frame_end - 4;
                let checksum = crc32c(&mutated[frame_start..payload_end]);
                mutated[payload_end..frame_end].copy_from_slice(&checksum.to_le_bytes());
                fs::write(&path, &mutated).unwrap();
                match Store::open(&path) {
                    Err(error) => assert_typed(&error, &path, Kind::RecordChecksum, start as u64),
                    Ok(_) => panic!("flip {index}:{bit} accepted after frame CRC rewrite"),
                }
                assert_eq!(fs::read(&path).unwrap(), mutated, "flip {index}:{bit}");
            }
        }
    }
    assert_eq!(recomputed, RECOMPUTED_BITFLIPS);
}

fn field_case(name: &str, bad: [u8; RECORD_LEN], kind: Kind, in_frame_two: bool, offset: u64) {
    let f1 = raw_frame(&[
        raw_record(0x1111_2222_3333_4444, BITS_A, 5, 40, 1, 0),
        raw_record(2, 0, 0, 255, 1, 0),
    ]);
    let good = raw_record(4, 0, 7, 50, 1, 0);
    let bytes = if in_frame_two {
        raw_file(&[f1, raw_frame(&[good, bad])])
    } else {
        raw_file(&[raw_frame(&[bad, good])])
    };
    let dir = TempDir::new(name);
    let path = dir.join("db.proofdb");
    fs::write(&path, &bytes).unwrap();
    match Store::open(&path) {
        Err(error) => assert_typed(&error, &path, kind, offset),
        Ok(_) => panic!("{name}: field corruption accepted"),
    }
    assert_eq!(fs::read(&path).unwrap(), bytes, "{name}");
    assert!(bytes.len() > HEADER_LEN);
}

#[test]
fn record_field_corruptions_with_valid_crcs_fail_typed() {
    let cases: [(&str, [u8; RECORD_LEN], Kind); 7] = [
        (
            "version",
            raw_record(7, 0, 1, 10, 2, 0),
            Kind::UnsupportedRecordVersion,
        ),
        (
            "reserved",
            raw_record(7, 0, 1, 10, 1, 1),
            Kind::InvalidRecordReserved,
        ),
        (
            "move-kind",
            raw_record(7, (7 << 12) | 1 | (2 << 6), 1, 10, 1, 0),
            Kind::InvalidRecordMove,
        ),
        (
            "move-same-square",
            raw_record(7, 5 | (5 << 6), 1, 10, 1, 0),
            Kind::InvalidRecordMove,
        ),
        (
            "length",
            raw_record(7, 0, 1024, 10, 1, 0),
            Kind::InvalidRecordLength,
        ),
        (
            "limit-100",
            raw_record(7, 0, 1, 100, 1, 0),
            Kind::InvalidRecordLimit,
        ),
        (
            "limit-254",
            raw_record(7, 0, 1, 254, 1, 0),
            Kind::InvalidRecordLimit,
        ),
    ];
    for (name, bad, kind) in cases {
        field_case(name, bad, kind, false, (HEADER_LEN + 8) as u64);
        field_case(name, bad, kind, true, (64 + 8 + RECORD_LEN) as u64);
    }
    // 7 fixtures in two positions; the count constant tracks the matrix.
    assert_eq!(FIELD_CORRUPTIONS, 14);
}

#[test]
fn first_create_commit_syncs_the_parent_directory() {
    let dir = TempDir::new("dirsync");
    let path = dir.join("db.proofdb");
    frame::reset_dir_syncs();
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(1, fact(1, 0)).unwrap());
    store.commit().unwrap();
    assert_eq!(
        frame::dir_syncs(),
        1,
        "first create must sync its directory"
    );
    assert!(store.add(2, fact(2, 0)).unwrap());
    store.commit().unwrap();
    assert_eq!(frame::dir_syncs(), 1, "append must not sync the directory");
}

fn kill_commit_fact(key: u64) -> Fact {
    fact((key % 1000) as u32, (key % 100) as u32)
}

fn prefix_facts() -> Vec<(u64, Fact)> {
    PREFIX
        .iter()
        .map(|&(key, length, limit)| (key, fact(length, limit)))
        .collect()
}

fn prefix_template(dir: &TempDir) -> Vec<u8> {
    let path = dir.join("prefix.proofdb");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(11, fact(1, 0)).unwrap());
    assert!(store.add(12, fact(2, 10)).unwrap());
    store.commit().unwrap();
    assert!(store.add(13, fact(3, 99)).unwrap());
    store.commit().unwrap();
    fs::read(&path).unwrap()
}

fn temp_files(dir: &Path, name: &str) -> Vec<PathBuf> {
    let prefix = format!(".{name}.");
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| {
            entry.file_name().to_string_lossy().starts_with(&prefix)
                && entry.file_name().to_string_lossy().ends_with(".tmp")
        })
        .map(|entry| entry.path())
        .collect();
    out.sort();
    out
}

fn temp_counter(path: &Path, name: &str) -> Option<u64> {
    let prefix = format!(".{name}.");
    let file = path.file_name()?.to_str()?;
    let middle = file.strip_prefix(&prefix)?.strip_suffix(".tmp")?;
    middle.split('.').nth(1)?.parse::<u64>().ok()
}

fn max_temp_counter(dir: &Path, name: &str) -> Option<u64> {
    let prefix = format!(".{name}.");
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let file = entry.file_name();
            let file = file.to_str()?;
            if !file.starts_with(&prefix) || !file.ends_with(".tmp") {
                return None;
            }
            temp_counter(&entry.path(), name)
        })
        .max()
}

fn wait_for(child: &mut Child, label: &str, mut ready: impl FnMut() -> bool) {
    let start = Instant::now();
    loop {
        if ready() {
            return;
        }
        if let Some(status) = child.try_wait().unwrap() {
            panic!("child exited with {status} before {label}");
        }
        if start.elapsed() > Duration::from_secs(20) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("timed out waiting for {label}");
        }
        std::thread::yield_now();
    }
}

fn spawn_child(mode: &str, db: &Path, marker: &Path) -> Child {
    let exe = std::env::current_exe().unwrap();
    Command::new(exe)
        .args([
            "--exact",
            "store::crash_tests::crash_child_worker",
            "--ignored",
            "--nocapture",
        ])
        .env("PROOFDB_CRASH_MODE", mode)
        .env("PROOFDB_CRASH_DB", db)
        .env("PROOFDB_CRASH_MARKER", marker)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

#[test]
#[ignore = "slow: spawns and kills child processes for the crash harness"]
fn crash_child_worker() {
    let Ok(mode) = std::env::var("PROOFDB_CRASH_MODE") else {
        return;
    };
    let db = PathBuf::from(std::env::var("PROOFDB_CRASH_DB").unwrap());
    let marker = PathBuf::from(std::env::var("PROOFDB_CRASH_MARKER").unwrap());
    match mode.as_str() {
        "commit" => {
            let mut store = Store::open(&db).unwrap();
            let mut base = CHILD_KEYS_BASE;
            loop {
                for i in 0..CHILD_COMMIT_RECORDS as u64 {
                    let key = base + i;
                    store.add(key, kill_commit_fact(key)).unwrap();
                }
                fs::write(&marker, b"commit").unwrap();
                store.commit().unwrap();
                let _ = fs::remove_file(&marker);
                base += CHILD_COMMIT_RECORDS as u64;
            }
        }
        "compact" => {
            let mut store = Store::open(&db).unwrap();
            loop {
                fs::write(&marker, b"compact").unwrap();
                store.compact().unwrap();
                let _ = fs::remove_file(&marker);
            }
        }
        other => panic!("unknown child mode {other}"),
    }
}

fn check_child_frames(store: &Store, prefix: &[(u64, Fact)]) -> (usize, usize) {
    let frame_len = 8 + CHILD_COMMIT_RECORDS * RECORD_LEN + 4;
    for &(key, value) in prefix {
        assert_eq!(store.get(key, 0), Some(value), "lost prefix fact {key}");
    }
    let mut counts: std::collections::BTreeMap<u64, usize> = std::collections::BTreeMap::new();
    let mut dead_keys = 0usize;
    for &key in store.live.keys() {
        if key == REPAIR_KEY {
            continue;
        }
        if key >= CHILD_KEYS_BASE {
            let index = (key - CHILD_KEYS_BASE) / CHILD_COMMIT_RECORDS as u64;
            *counts.entry(index).or_default() += 1;
            assert_eq!(
                store.get(key, 0),
                Some(kill_commit_fact(key)),
                "wrong child fact {key}"
            );
            continue;
        }
        if !prefix.iter().any(|&(pkey, _)| pkey == key) {
            dead_keys += 1;
        }
    }
    assert_eq!(dead_keys, 0, "unexpected keys loaded");
    let mut frames = 0usize;
    for (index, count) in &counts {
        assert_eq!(
            *count, CHILD_COMMIT_RECORDS,
            "partial child frame {index} loaded"
        );
        assert_eq!(*index, frames as u64, "non-contiguous child frame {index}");
        frames += 1;
    }
    let ignored = store.stats().ignored_tail_bytes;
    if ignored > 0 {
        assert!(
            ignored < frame_len as u64,
            "ignored tail {ignored} exceeds a frame"
        );
    }
    (frames, if ignored > 0 { 1 } else { 0 })
}

#[test]
#[ignore = "slow: spawns and kills child processes for the crash harness"]
fn killed_commits_preserve_the_committed_prefix_and_sibling_proof() {
    let template_dir = TempDir::new("commit-template");
    let prefix_bytes = prefix_template(&template_dir);
    let prefix = prefix_facts();
    let mut append_in_flight = 0usize;
    let mut torn_tails = 0usize;
    let mut complete_extra_frames = 0usize;
    for trial in 0..KILL_COMMIT_TRIALS {
        let dir = TempDir::new(&format!("kill-commit-{trial}"));
        let db = dir.join("db.proofdb");
        let pvr = dir.join("sibling.pvr");
        let marker = dir.join("inflight");
        fs::write(&db, &prefix_bytes).unwrap();
        fs::write(&pvr, SIBLING_PVR).unwrap();
        let prefix_len = prefix_bytes.len() as u64;
        let mut child = spawn_child("commit", &db, &marker);
        let mut saw_in_flight = false;
        wait_for(&mut child, "commit append in flight", || {
            let grown = fs::metadata(&db).is_ok_and(|meta| meta.len() > prefix_len);
            if marker.exists() && grown {
                saw_in_flight = true;
                true
            } else {
                false
            }
        });
        let seen_at_kill = marker.exists() && fs::metadata(&db).unwrap().len() > prefix_len;
        child.kill().unwrap();
        let status = child.wait().unwrap();
        assert!(!status.success(), "killed child reported success");
        if saw_in_flight && seen_at_kill && marker.exists() {
            append_in_flight += 1;
        }
        assert_eq!(
            fs::read(&pvr).unwrap(),
            SIBLING_PVR,
            "trial {trial}: sibling proof changed"
        );
        let store = Store::open(&db).unwrap();
        let (frames, torn) = check_child_frames(&store, &prefix);
        torn_tails += torn;
        if frames > 0 {
            complete_extra_frames += 1;
        }
        drop(store);
        if torn == 1 {
            let mut store = Store::open(&db).unwrap();
            assert!(store.add(REPAIR_KEY, fact(11, 11)).unwrap());
            store.commit().unwrap();
            let repaired = Store::open(&db).unwrap();
            assert_eq!(repaired.stats().ignored_tail_bytes, 0);
            let (_, still_torn) = check_child_frames(&repaired, &prefix);
            assert_eq!(still_torn, 0);
            assert_eq!(repaired.get(REPAIR_KEY, 0), Some(fact(11, 11)));
        }
        assert_eq!(fs::read(&pvr).unwrap(), SIBLING_PVR);
    }
    assert_eq!(KILL_COMMIT_TRIALS, 8);
    assert!(
        append_in_flight >= 1,
        "no commit-kill trial was killed with an append in flight"
    );
    println!(
        "commit-kill trials={KILL_COMMIT_TRIALS} append_in_flight={append_in_flight} \
         torn_tails={torn_tails} extra_complete={complete_extra_frames}"
    );
}

fn compact_live_fact(key: u64) -> Fact {
    fact((key % 1000) as u32 + 1, 60)
}

fn compact_template(dir: &TempDir) -> (Vec<u8>, Vec<u8>) {
    let path = dir.join("compact.proofdb");
    let mut store = Store::open(&path).unwrap();
    for key in 1..=COMPACT_LIVE_KEYS {
        let first = fact((key % 1000) as u32 + 2, 50);
        store.add(key, first).unwrap();
        store.add(key, compact_live_fact(key)).unwrap();
    }
    store.commit().unwrap();
    let old = fs::read(&path).unwrap();
    let report = store.compact().unwrap();
    assert_eq!(report.dead_dropped, COMPACT_LIVE_KEYS);
    let new = fs::read(&path).unwrap();
    assert_ne!(old, new);
    (old, new)
}

fn assert_compaction_target(store: &Store, expected_dead: u64) {
    assert_eq!(store.stats().entries, COMPACT_LIVE_KEYS);
    assert_eq!(store.stats().dead_records, expected_dead);
    assert_eq!(store.stats().ignored_tail_bytes, 0);
    for key in 1..=COMPACT_LIVE_KEYS {
        assert_eq!(
            store.get(key, 0),
            Some(compact_live_fact(key)),
            "lost or wrong fact {key}"
        );
    }
}

#[test]
#[ignore = "slow: spawns and kills child processes for the crash harness"]
fn killed_compactions_leave_old_or_new_whole_and_clean_stale_temps() {
    let template_dir = TempDir::new("compact-template");
    let (old_bytes, new_bytes) = compact_template(&template_dir);
    let mut old_seen = 0usize;
    let mut new_seen = 0usize;
    let mut stale_after_kill = 0usize;
    let mut cleaned_stale = 0usize;
    for trial in 0..KILL_COMPACT_TRIALS {
        let dir = TempDir::new(&format!("kill-compact-{trial}"));
        let db = dir.join("db.proofdb");
        let pvr = dir.join("sibling.pvr");
        let marker = dir.join("inflight");
        fs::write(&db, &old_bytes).unwrap();
        fs::write(&pvr, SIBLING_PVR).unwrap();
        let mut child = spawn_child("compact", &db, &marker);
        let second_compaction = trial % 2 == 1;
        wait_for(&mut child, "compaction temp in flight", || {
            if !marker.exists() || temp_files(dir.path(), "db.proofdb").is_empty() {
                return false;
            }
            if second_compaction {
                max_temp_counter(dir.path(), "db.proofdb").is_some_and(|counter| counter >= 2)
            } else {
                true
            }
        });
        let temp_at_kill = !temp_files(dir.path(), "db.proofdb").is_empty();
        child.kill().unwrap();
        let status = child.wait().unwrap();
        assert!(!status.success(), "killed child reported success");
        assert_eq!(fs::read(&pvr).unwrap(), SIBLING_PVR);
        let bytes = fs::read(&db).unwrap();
        let expected_dead = if bytes == old_bytes {
            old_seen += 1;
            COMPACT_LIVE_KEYS
        } else if bytes == new_bytes {
            new_seen += 1;
            0
        } else {
            panic!("trial {trial}: target is neither old nor new whole file");
        };
        let store = Store::open(&db).unwrap();
        assert_compaction_target(&store, expected_dead);
        drop(store);
        let stale = temp_files(dir.path(), "db.proofdb");
        if !stale.is_empty() {
            assert!(temp_at_kill);
            stale_after_kill += 1;
            let mut store = Store::open(&db).unwrap();
            store.compact().unwrap();
            assert!(
                temp_files(dir.path(), "db.proofdb").is_empty(),
                "trial {trial}: next compaction left a stale temp"
            );
            assert!(fs::read(&db).unwrap() == new_bytes);
            let reopened = Store::open(&db).unwrap();
            assert_compaction_target(&reopened, 0);
            cleaned_stale += 1;
        }
        assert_eq!(fs::read(&pvr).unwrap(), SIBLING_PVR);
    }
    assert_eq!(KILL_COMPACT_TRIALS, 8);
    assert_eq!(old_seen + new_seen, KILL_COMPACT_TRIALS);
    assert_eq!(stale_after_kill, cleaned_stale);
    assert!(
        stale_after_kill >= 1,
        "no killed compaction left a stale temp to clean"
    );
    println!(
        "compaction-kill trials={KILL_COMPACT_TRIALS} old_target={old_seen} \
         new_target={new_seen} stale_temp={stale_after_kill} cleaned={cleaned_stale}"
    );
}
