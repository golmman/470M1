//! Contract tests for the proofdb v1 codec, recovery load, dominance
//! semantics, stats, commit and deterministic compaction.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::compact::write_temp;
use super::crc::crc32c;
use super::frame::{self, HEADER_LEN, MAX_PAYLOAD, MAX_RECORDS, check_count, encode_header};
use super::record::{self, RECORD_LEN, move_bits};
use super::{ANY, Fact, Health, IoOp, MAX_LENGTH, MAX_LIMIT, Store, VERSION};
use crate::board::Move;

static NEXT_DIR: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> TempDir {
        let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("470m1-store-{}-{label}-{id}", std::process::id()));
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

fn unhex(text: &str) -> Vec<u8> {
    let clean: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    assert_eq!(clean.len() % 2, 0);
    (0..clean.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&clean[i..i + 2], 16).unwrap())
        .collect()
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

fn sorted_live_key(key: u64, fact: &Fact) -> (u64, u32, u32, u16) {
    (key, fact.length, fact.limit, move_bits(fact))
}

#[test]
fn header_and_wire_bytes_are_pinned() {
    assert_eq!(HEADER_LEN, 12);
    assert_eq!(RECORD_LEN, 20);
    assert_eq!(MAX_RECORDS, 1_048_576);
    assert_eq!(MAX_PAYLOAD, 20_971_520);
    assert_eq!(VERSION, 1);
    assert_eq!(MAX_LENGTH, 1023);
    assert_eq!(MAX_LIMIT, 99);
    assert_eq!(ANY, u32::MAX);
    assert_eq!(encode_header().to_vec(), unhex("3437304d3150444201000000"));

    let golden_fact = moved(0x36ca, 1023, ANY);
    let record = record::encode(0x0102_0304_0506_0708, &golden_fact, Path::new("golden")).unwrap();
    assert_eq!(
        record.to_vec(),
        unhex("0807060504030201ca36ff03ff01000042ab1db6")
    );

    let frame_fact = fact(4, 99);
    let frame = frame::encode_frame(&[(7, frame_fact)], Path::new("golden")).unwrap();
    assert_eq!(
        frame,
        unhex("010000001400000007000000000000000000040063010000ae31999e05b232c6")
    );
}

#[test]
fn crc_has_the_castagnoli_check_vector() {
    assert_eq!(crc32c(b"123456789"), 0xE306_9283);
    assert_eq!(crc32c(b""), 0);
}

#[test]
fn record_round_trips_corner_values() {
    let path = Path::new("roundtrip");
    let moves = [None, Some(Move::from_proof_bits(1))];
    let lengths = [0u32, 1023];
    let limits = [0u32, 99, ANY];
    for key in [0u64, u64::MAX] {
        for m in moves {
            for length in lengths {
                for limit in limits {
                    let expected = Fact { m, length, limit };
                    let bytes = record::encode(key, &expected, path).unwrap();
                    let (got_key, got) = record::decode(&bytes, path, 0).unwrap();
                    assert_eq!(got_key, key);
                    assert_eq!(got, expected);
                    assert_eq!(record::encode(got_key, &got, path).unwrap(), bytes);
                }
            }
        }
    }
}

#[test]
fn record_round_trips_every_valid_move_bits() {
    let path = Path::new("all-moves");
    let mut checked = 0usize;
    for kind in 0..=6u16 {
        for from in 0..64u16 {
            for to in 0..64u16 {
                if from == to {
                    continue;
                }
                let bits = from | (to << 6) | (kind << 12);
                let expected = moved(bits, 7, 50);
                let bytes = record::encode(17, &expected, path).unwrap();
                let (key, got) = record::decode(&bytes, path, 0).unwrap();
                assert_eq!(key, 17);
                assert_eq!(got, expected);
                assert_eq!(move_bits(&got), bits);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 7 * 64 * 63);
}

#[test]
fn record_decode_rejects_every_invalid_field_at_its_offset() {
    let path = Path::new("bad-record");
    let offset = 1234u64;

    let valid = raw_record(1, 0, 4, 99, 1, 0);
    let mut bad_crc = valid;
    bad_crc[0] ^= 0xff;
    match record::decode(&bad_crc, path, offset) {
        Err(error) => {
            let text = error.to_string();
            match &error {
                super::Error::RecordChecksum {
                    path: got_path,
                    offset: got_offset,
                    expected,
                    got,
                } => {
                    assert_eq!(got_path.as_path(), path);
                    assert_eq!(*got_offset, offset);
                    assert_ne!(expected, got);
                }
                other => panic!("expected RecordChecksum, got {other:?}"),
            }
            assert!(text.contains("bad-record"));
            assert!(text.contains("record checksum mismatch at offset 1234"));
            assert!(text.contains("restore the file from a backup"));
        }
        Ok(_) => panic!("expected RecordChecksum, got Ok"),
    }

    for version in [0u8, 2, 255] {
        let bytes = raw_record(1, 0, 4, 99, version, 0);
        match record::decode(&bytes, path, offset) {
            Err(super::Error::UnsupportedRecordVersion {
                path: got_path,
                offset: got_offset,
                version: got_version,
            }) => {
                assert_eq!(got_path, path);
                assert_eq!(got_offset, offset);
                assert_eq!(got_version, version);
            }
            other => panic!("expected UnsupportedRecordVersion, got {other:?}"),
        }
    }

    for reserved in [1u16, u16::MAX] {
        let bytes = raw_record(1, 0, 4, 99, 1, reserved);
        match record::decode(&bytes, path, offset) {
            Err(super::Error::InvalidRecordReserved {
                offset: got_offset,
                reserved: got_reserved,
                ..
            }) => {
                assert_eq!(got_offset, offset);
                assert_eq!(got_reserved, reserved);
            }
            other => panic!("expected InvalidRecordReserved, got {other:?}"),
        }
    }

    for bits in [
        0x8000u16,
        0x7000,
        0x9001,
        5 | (5 << 6),
        1 | (1 << 6) | (6 << 12),
    ] {
        let bytes = raw_record(1, bits, 4, 99, 1, 0);
        match record::decode(&bytes, path, offset) {
            Err(super::Error::InvalidRecordMove {
                offset: got_offset,
                bits: got_bits,
                ..
            }) => {
                assert_eq!(got_offset, offset);
                assert_eq!(got_bits, bits);
            }
            other => panic!("expected InvalidRecordMove for {bits:#x}, got {other:?}"),
        }
    }

    for length in [1024u16, 65535] {
        let bytes = raw_record(1, 0, length, 99, 1, 0);
        match record::decode(&bytes, path, offset) {
            Err(super::Error::InvalidRecordLength {
                offset: got_offset,
                length: got_length,
                ..
            }) => {
                assert_eq!(got_offset, offset);
                assert_eq!(got_length, length);
            }
            other => panic!("expected InvalidRecordLength, got {other:?}"),
        }
    }

    for limit in [100u8, 128, 254] {
        let bytes = raw_record(1, 0, 4, limit, 1, 0);
        match record::decode(&bytes, path, offset) {
            Err(super::Error::InvalidRecordLimit {
                offset: got_offset,
                limit: got_limit,
                ..
            }) => {
                assert_eq!(got_offset, offset);
                assert_eq!(got_limit, limit);
            }
            other => panic!("expected InvalidRecordLimit, got {other:?}"),
        }
    }

    let mut both = raw_record(1, 0, 4, 99, 2, 1);
    both[0] ^= 1;
    match record::decode(&both, path, offset) {
        Err(super::Error::RecordChecksum { .. }) => {}
        other => panic!("checksum must be checked before fields, got {other:?}"),
    }

    for valid in [
        raw_record(0, 0, 0, 0, 1, 0),
        raw_record(u64::MAX, 0x36ca, 1023, 255, 1, 0),
    ] {
        assert!(record::decode(&valid, path, offset).is_ok());
    }
}

#[test]
fn header_rejects_invalid_fields_through_open() {
    let dir = TempDir::new("bad-header");
    let path = dir.join("headers.proofdb");

    for len in [0usize, 1, 11] {
        fs::write(&path, &encode_header()[..len]).unwrap();
        match Store::open(&path) {
            Err(super::Error::TruncatedHeader { bytes, .. }) => {
                assert_eq!(bytes, len as u64);
            }
            other => panic!("expected TruncatedHeader, got {other:?}"),
        }
    }

    let mut bad_magic = encode_header();
    bad_magic[0] = b'X';
    fs::write(&path, bad_magic).unwrap();
    match Store::open(&path) {
        Err(error @ super::Error::InvalidMagic { .. }) => {
            assert!(error.to_string().contains("bad magic at offset 0"));
            assert!(error.to_string().contains("restore the file from a backup"));
        }
        other => panic!("expected InvalidMagic, got {other:?}"),
    }

    for version in [0u16, 2, u16::MAX] {
        let mut bytes = encode_header();
        bytes[8..10].copy_from_slice(&version.to_le_bytes());
        fs::write(&path, bytes).unwrap();
        match Store::open(&path) {
            Err(super::Error::UnsupportedFileVersion { version: got, .. }) => {
                assert_eq!(got, version)
            }
            other => panic!("expected UnsupportedFileVersion, got {other:?}"),
        }
    }

    for reserved in [1u16, u16::MAX] {
        let mut bytes = encode_header();
        bytes[10..12].copy_from_slice(&reserved.to_le_bytes());
        fs::write(&path, bytes).unwrap();
        match Store::open(&path) {
            Err(super::Error::InvalidHeaderReserved { reserved: got, .. }) => {
                assert_eq!(got, reserved)
            }
            other => panic!("expected InvalidHeaderReserved, got {other:?}"),
        }
    }
}

#[test]
fn frame_counts_and_bad_lengths_fail_at_the_frame_offset() {
    check_count(1, Path::new("f")).unwrap();
    check_count(MAX_RECORDS, Path::new("f")).unwrap();
    match check_count(0, Path::new("f")) {
        Err(super::Error::FrameCount { count: 0, .. }) => {}
        other => panic!("expected FrameCount(0), got {other:?}"),
    }
    match check_count(MAX_RECORDS + 1, Path::new("f")) {
        Err(super::Error::FrameCount { count, .. }) => assert_eq!(count, MAX_RECORDS + 1),
        other => panic!("expected FrameCount(max+1), got {other:?}"),
    }

    let dir = TempDir::new("bad-frame-length");
    let path = dir.join("bad.proofdb");
    let cases: [(u32, u32); 4] = [(0, 0), (1, 19), (1, 40), (1_048_577, 20_971_540)];
    for (count, payload) in cases {
        let mut bytes = encode_header().to_vec();
        bytes.extend_from_slice(&count.to_le_bytes());
        bytes.extend_from_slice(&payload.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        fs::write(&path, bytes).unwrap();
        match Store::open(&path) {
            Err(error @ super::Error::BadFrameLength { offset, .. }) => {
                assert_eq!(offset, 12);
                let text = error.to_string();
                assert!(text.contains("bad frame length at offset 12"));
                assert!(text.contains("restore the file from a backup"));
            }
            other => panic!("expected BadFrameLength, got {other:?}"),
        }
    }
}

#[test]
fn load_finds_corruption_at_exact_frame_and_record_offsets() {
    let dir = TempDir::new("corruption-offsets");
    let path = dir.join("corrupt.proofdb");

    let record = raw_record(7, 0, 4, 99, 1, 0);
    let frame = raw_frame(&[record]);

    let mut bad_checksum = frame.clone();
    let last = bad_checksum.len() - 1;
    bad_checksum[last] ^= 0xff;
    fs::write(&path, raw_file(&[bad_checksum])).unwrap();
    match Store::open(&path) {
        Err(error @ super::Error::FrameChecksum { offset, .. }) => {
            assert_eq!(offset, 12);
            let text = error.to_string();
            assert!(text.contains("frame checksum mismatch at offset 12"));
            assert!(text.contains("restore the file from a backup"));
        }
        other => panic!("expected FrameChecksum, got {other:?}"),
    }

    let bad_version = raw_record(7, 0, 4, 99, 2, 0);
    fs::write(&path, raw_file(&[raw_frame(&[bad_version])])).unwrap();
    match Store::open(&path) {
        Err(error @ super::Error::UnsupportedRecordVersion { offset, .. }) => {
            assert_eq!(offset, 20);
            let text = error.to_string();
            assert!(text.contains("record version 2 at offset 20"));
            assert!(text.contains("upgrade 470MI or use a version-1 database"));
        }
        other => panic!("expected UnsupportedRecordVersion, got {other:?}"),
    }

    let first = raw_record(1, 0, 1, 0, 1, 0);
    let second_frame = raw_frame(&[
        raw_record(2, 0, 2, 0, 1, 0),
        raw_record(3, 0, 1024, 0, 1, 0),
    ]);
    let bytes = raw_file(&[raw_frame(&[first]), second_frame]);
    fs::write(&path, bytes).unwrap();
    match Store::open(&path) {
        Err(super::Error::InvalidRecordLength { offset, length, .. }) => {
            assert_eq!(offset, 44 + 8 + 20);
            assert_eq!(length, 1024);
        }
        other => panic!("expected InvalidRecordLength at second record, got {other:?}"),
    }
}

#[test]
fn truncated_tails_are_ignored_and_counted() {
    let dir = TempDir::new("truncated");
    let path = dir.join("trunc.proofdb");
    let frame1 = raw_frame(&[raw_record(1, 0, 1, 0, 1, 0)]);
    let frame2 = raw_frame(&[raw_record(2, 0, 2, 0, 1, 0), raw_record(3, 0, 3, 0, 1, 0)]);
    let full = raw_file(&[frame1.clone(), frame2.clone()]);
    let frame2_offset = HEADER_LEN + frame1.len();
    for cut in (frame2_offset + 1)..full.len() {
        fs::write(&path, &full[..cut]).unwrap();
        let store = Store::open(&path).unwrap();
        let stats = store.stats();
        assert_eq!(stats.entries, 1, "cut {cut}");
        assert_eq!(stats.records, 1, "cut {cut}");
        assert_eq!(stats.frames, 1, "cut {cut}");
        assert_eq!(stats.bytes, cut as u64, "cut {cut}");
        assert_eq!(
            stats.ignored_tail_bytes,
            (cut - frame2_offset) as u64,
            "cut {cut}"
        );
        assert_eq!(store.get(1, 0).map(|f| f.length), Some(1));
        assert!(store.get(2, 0).is_none());
    }

    let mut with_garbage = full.clone();
    with_garbage.extend_from_slice(&[0u8; 5]);
    fs::write(&path, &with_garbage).unwrap();
    let store = Store::open(&path).unwrap();
    assert_eq!(store.stats().ignored_tail_bytes, 5);
    assert_eq!(store.stats().entries, 3);

    with_garbage.truncate(full.len());
    with_garbage.extend_from_slice(&[0u8; 12]);
    fs::write(&path, &with_garbage).unwrap();
    match Store::open(&path) {
        Err(super::Error::BadFrameLength { offset, .. }) => {
            assert_eq!(offset, full.len() as u64);
        }
        other => panic!("expected BadFrameLength on 12-byte garbage tail, got {other:?}"),
    }
}

#[test]
fn missing_path_opens_empty_and_first_commit_writes_header_and_frame() {
    let dir = TempDir::new("missing");
    let path = dir.join("new.proofdb");
    let mut store = Store::open(&path).unwrap();
    assert!(!path.exists());
    let empty = store.stats();
    assert_eq!(empty.version, VERSION);
    assert_eq!(empty.entries, 0);
    assert_eq!(empty.records, 0);
    assert_eq!(empty.dead_records, 0);
    assert_eq!(empty.live_keys, 0);
    assert_eq!(empty.frames, 0);
    assert_eq!(empty.bytes, 0);
    assert_eq!(empty.length_min, None);
    assert_eq!(empty.length_max, None);
    assert_eq!(empty.limit_min, None);
    assert_eq!(empty.limit_max, None);
    assert_eq!(empty.any, 0);
    assert_eq!(empty.health, Health::Ok);
    assert_eq!(empty.ignored_tail_bytes, 0);
    assert!(!empty.compaction_due);

    store.commit().unwrap();
    assert!(!path.exists());

    assert!(store.add(7, fact(4, 99)).unwrap());
    store.commit().unwrap();
    let expected = raw_file(&[unhex(
        "010000001400000007000000000000000000040063010000ae31999e05b232c6",
    )]);
    assert_eq!(fs::read(&path).unwrap(), expected);
    let stats = store.stats();
    assert_eq!(stats.entries, 1);
    assert_eq!(stats.records, 1);
    assert_eq!(stats.dead_records, 0);
    assert_eq!(stats.frames, 1);
    assert_eq!(stats.bytes, 44);
    assert_eq!(stats.length_min, Some(4));
    assert_eq!(stats.length_max, Some(4));
    assert_eq!(stats.limit_min, Some(99));
    assert_eq!(stats.limit_max, Some(99));
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.stats(), stats);
    assert_eq!(reopened.get(7, 0), Some(fact(4, 99)));
}

#[test]
fn header_only_file_loads_empty_and_compacts_to_header_only() {
    let dir = TempDir::new("header-only");
    let path = dir.join("empty.proofdb");
    fs::write(&path, encode_header()).unwrap();
    let store = Store::open(&path).unwrap();
    let stats = store.stats();
    assert_eq!(stats.entries, 0);
    assert_eq!(stats.records, 0);
    assert_eq!(stats.frames, 0);
    assert_eq!(stats.bytes, 12);

    let missing = dir.join("missing.proofdb");
    let mut empty = Store::open(&missing).unwrap();
    let report = empty.compact().unwrap();
    assert_eq!(report.entries, 0);
    assert_eq!(report.records_before, 0);
    assert_eq!(report.records_after, 0);
    assert_eq!(report.dead_dropped, 0);
    assert_eq!(report.bytes_before, 0);
    assert_eq!(report.bytes_after, 12);
    assert_eq!(fs::read(&missing).unwrap(), encode_header());
    assert_eq!(empty.stats().bytes, 12);
    assert_eq!(empty.stats().frames, 0);
    let report = empty.compact().unwrap();
    assert_eq!(report.bytes_before, 12);
    assert_eq!(report.bytes_after, 12);
}

#[test]
fn add_get_follow_the_proof_table_contract() {
    let dir = TempDir::new("semantics");
    let path = dir.join("sem.proofdb");
    let mut store = Store::open(&path).unwrap();

    assert!(store.add(7, fact(5, 40)).unwrap());
    assert!(store.add(7, fact(9, 80)).unwrap());
    assert_eq!(store.get(7, 30).map(|f| f.length), Some(5));
    assert_eq!(store.get(7, 60).map(|f| f.length), Some(9));
    assert!(store.get(7, 90).is_none());

    assert!(store.add(7, fact(5, 90)).unwrap());
    assert_eq!(store.get(7, 85).map(|f| f.length), Some(5));
    assert_eq!(store.get(7, 91), None);
    let stats = store.stats();
    assert_eq!(stats.entries, 1);
    assert_eq!(stats.records, 3);
    assert_eq!(stats.dead_records, 2);
    assert_eq!(stats.live_keys, 1);

    assert!(!store.add(7, fact(6, 50)).unwrap());
    assert!(!store.add(7, fact(5, 90)).unwrap());
    let after_ignored = store.stats();
    assert_eq!(after_ignored.records, 3);
    assert_eq!(after_ignored.entries, 1);
    assert_eq!(after_ignored.dead_records, 2);

    assert!(store.get(8, 0).is_none());
    assert!(store.add(0, fact(0, ANY)).unwrap());
    assert_eq!(store.get(0, 1000).map(|f| f.limit), Some(ANY));
    assert_eq!(store.get(0, u32::MAX).map(|f| f.limit), Some(ANY));
    assert!(store.add(u64::MAX, moved(0x36ca, 1023, 99)).unwrap());
    assert_eq!(store.get(u64::MAX, 99), Some(moved(0x36ca, 1023, 99)));
    assert!(store.get(u64::MAX, 100).is_none());

    store.commit().unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.get(7, 60).map(|f| f.length), Some(5));
    assert_eq!(reopened.get(7, 90).map(|f| f.length), Some(5));
    assert_eq!(reopened.get(0, 1000).map(|f| f.limit), Some(ANY));
    assert_eq!(reopened.get(u64::MAX, 99), Some(moved(0x36ca, 1023, 99)));
}

#[test]
fn trade_offs_and_any_survive_reload_with_ranges() {
    let dir = TempDir::new("tradeoffs");
    let path = dir.join("trade.proofdb");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(5, fact(5, 40)).unwrap());
    assert!(store.add(5, fact(9, 80)).unwrap());
    assert!(store.add(5, fact(20, ANY)).unwrap());
    assert!(store.add(0, fact(0, 0)).unwrap());
    assert!(store.add(9, moved(1, 10, 99)).unwrap());
    store.commit().unwrap();

    let before = store.stats();
    assert_eq!(before.entries, 5);
    assert_eq!(before.live_keys, 3);
    assert_eq!(before.length_min, Some(0));
    assert_eq!(before.length_max, Some(20));
    assert_eq!(before.limit_min, Some(0));
    assert_eq!(before.limit_max, Some(ANY));
    assert_eq!(before.any, 1);

    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.stats(), before);
    for (key, counter, length) in [
        (5, 0, Some(5)),
        (5, 40, Some(5)),
        (5, 41, Some(9)),
        (5, 80, Some(9)),
        (5, 81, Some(20)),
        (5, 1000, Some(20)),
        (5, u32::MAX, Some(20)),
        (0, 0, Some(0)),
        (0, 1, None),
        (9, 99, Some(10)),
        (9, 100, None),
    ] {
        assert_eq!(
            reopened.get(key, counter).map(|f| f.length),
            length,
            "key {key} counter {counter}"
        );
    }
}

#[test]
fn replay_derives_the_same_live_dead_and_counts_as_adding() {
    let dir = TempDir::new("replay");
    let path = dir.join("replay.proofdb");
    let mut store = Store::open(&path).unwrap();
    for (key, value) in [
        (1, fact(5, 40)),
        (1, fact(5, 90)),
        (2, fact(3, 50)),
        (2, fact(8, 80)),
        (2, fact(9, 60)),
        (3, fact(0, ANY)),
    ] {
        let _ = store.add(key, value).unwrap();
    }
    store.commit().unwrap();
    let before = store.stats();
    assert_eq!(before.records, 5);
    assert_eq!(before.entries, 4);
    assert_eq!(before.dead_records, 1);
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.stats(), before);
    assert_eq!(reopened.get(1, 90).map(|f| f.length), Some(5));
    assert_eq!(reopened.get(2, 60).map(|f| f.length), Some(8));
    assert_eq!(reopened.get(2, 80).map(|f| f.length), Some(8));
    assert_eq!(reopened.get(2, 81), None);
    assert_eq!(reopened.get(3, 1000).map(|f| f.limit), Some(ANY));

    let mut duplicate = encode_header().to_vec();
    let record = record::encode(4, &fact(1, 10), &path).unwrap();
    let other = record::encode(4, &fact(1, 10), &path).unwrap();
    let frame = raw_frame(&[record, other]);
    duplicate.extend_from_slice(&frame);
    let dup_path = dir.join("dup.proofdb");
    fs::write(&dup_path, duplicate).unwrap();
    let dup = Store::open(&dup_path).unwrap();
    assert_eq!(dup.stats().entries, 1);
    assert_eq!(dup.stats().records, 2);
    assert_eq!(dup.stats().dead_records, 1);
}

#[test]
fn invalid_input_is_typed_and_changes_nothing() {
    let dir = TempDir::new("invalid-input");
    let path = dir.join("none.proofdb");
    let mut store = Store::open(&path).unwrap();
    let before = store.stats();

    match store.add(1, fact(MAX_LENGTH + 1, 0)) {
        Err(super::Error::InvalidInputLength { key: 1, length, .. }) => {
            assert_eq!(length, MAX_LENGTH + 1);
        }
        other => panic!("expected InvalidInputLength, got {other:?}"),
    }
    match store.add(1, fact(u32::MAX, 0)) {
        Err(super::Error::InvalidInputLength { .. }) => {}
        other => panic!("expected InvalidInputLength, got {other:?}"),
    }
    for limit in [MAX_LIMIT + 1, 254] {
        match store.add(1, fact(0, limit)) {
            Err(super::Error::InvalidInputLimit { limit: got, .. }) => assert_eq!(got, limit),
            other => panic!("expected InvalidInputLimit, got {other:?}"),
        }
    }
    let bad_move = Fact {
        m: Some(Move::default()),
        length: 1,
        limit: 1,
    };
    match store.add(1, bad_move) {
        Err(super::Error::InvalidInputMove {
            bits: 0, key: 1, ..
        }) => {}
        other => panic!("expected InvalidInputMove, got {other:?}"),
    }
    assert_eq!(store.stats(), before);
    assert!(!path.exists());
    assert!(store.add(1, fact(MAX_LENGTH, MAX_LIMIT)).unwrap());
    assert!(store.add(2, fact(0, ANY)).unwrap());
    assert_eq!(store.stats().entries, 2);
}

#[test]
fn commit_batches_pending_records_into_frames() {
    let dir = TempDir::new("commit-batches");
    let path = dir.join("batch.proofdb");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(1, fact(1, 10)).unwrap());
    assert!(store.add(2, fact(2, 20)).unwrap());
    store.commit().unwrap();
    let first = store.stats();
    assert_eq!(first.frames, 1);
    assert_eq!(first.records, 2);
    assert_eq!(first.bytes, 12 + 12 + 2 * 20);
    store.commit().unwrap();
    assert_eq!(store.stats(), first);

    assert!(store.add(1, fact(1, 30)).unwrap());
    store.commit().unwrap();
    let second = store.stats();
    assert_eq!(second.frames, 2);
    assert_eq!(second.records, 3);
    assert_eq!(second.entries, 2);
    assert_eq!(second.dead_records, 1);
    assert_eq!(second.bytes, first.bytes + 12 + 20);
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.stats(), second);
    assert_eq!(reopened.get(1, 29).map(|f| f.limit), Some(30));
    assert!(reopened.get(1, 31).is_none());
}

#[test]
fn truncated_tail_is_repaired_by_the_next_commit() {
    let dir = TempDir::new("repair-tail");
    let path = dir.join("repair.proofdb");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(1, fact(1, 0)).unwrap());
    assert!(store.add(2, fact(2, 0)).unwrap());
    store.commit().unwrap();
    let frame1_end = fs::metadata(&path).unwrap().len();
    assert!(store.add(3, fact(3, 0)).unwrap());
    assert!(store.add(4, fact(4, 0)).unwrap());
    store.commit().unwrap();
    let full_len = fs::metadata(&path).unwrap().len();
    assert_eq!(full_len, frame1_end + 12 + 2 * 20);
    let bytes = fs::read(&path).unwrap();
    fs::write(&path, &bytes[..full_len as usize - 5]).unwrap();

    let mut store = Store::open(&path).unwrap();
    let damaged = store.stats();
    assert_eq!(damaged.entries, 2);
    assert_eq!(damaged.records, 2);
    assert_eq!(damaged.frames, 1);
    assert_eq!(damaged.ignored_tail_bytes, full_len - frame1_end - 5);
    assert!(store.get(3, 0).is_none());
    assert!(store.add(5, fact(5, 0)).unwrap());
    store.commit().unwrap();
    let repaired = store.stats();
    assert_eq!(repaired.entries, 3);
    assert_eq!(repaired.records, 3);
    assert_eq!(repaired.frames, 2);
    assert_eq!(repaired.ignored_tail_bytes, 0);
    assert_eq!(repaired.bytes, fs::metadata(&path).unwrap().len());
    assert_eq!(repaired.bytes, frame1_end + 12 + 20);
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.stats(), repaired);
    assert_eq!(reopened.get(5, 0).map(|f| f.length), Some(5));
    assert!(reopened.get(3, 0).is_none());
}

#[test]
fn failed_commit_keeps_earlier_frames_and_can_retry() {
    let dir = TempDir::new("failed-commit");
    let path = dir.join("fail.proofdb");
    let backup = dir.join("backup.proofdb");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(1, fact(1, 0)).unwrap());
    store.commit().unwrap();
    let old_bytes = fs::read(&path).unwrap();
    let old_stats = store.stats();
    assert!(store.add(2, fact(2, 0)).unwrap());
    fs::rename(&path, &backup).unwrap();
    fs::create_dir(&path).unwrap();
    match store.commit() {
        Err(error @ super::Error::Io { .. }) => {
            assert!(error.to_string().contains("fail.proofdb"));
        }
        other => panic!("expected Io error, got {other:?}"),
    }
    assert_eq!(store.stats().records, old_stats.records + 1);
    fs::remove_dir(&path).unwrap();
    fs::rename(&backup, &path).unwrap();
    assert_eq!(fs::read(&path).unwrap(), old_bytes);
    store.commit().unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.stats().entries, 2);
    assert_eq!(reopened.stats().frames, 2);
    assert_eq!(reopened.get(1, 0).map(|f| f.length), Some(1));
    assert_eq!(reopened.get(2, 0).map(|f| f.length), Some(2));
}

#[test]
fn failed_new_file_commit_can_retry_after_the_path_is_free() {
    let dir = TempDir::new("failed-new");
    let path = dir.join("new-fail.proofdb");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(1, fact(1, 0)).unwrap());
    fs::create_dir(&path).unwrap();
    match store.commit() {
        Err(error @ super::Error::Io { op: IoOp::Open, .. }) => {
            assert!(error.to_string().contains("check the path"));
        }
        other => panic!("expected open Io error, got {other:?}"),
    }
    fs::remove_dir(&path).unwrap();
    store.commit().unwrap();
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.stats().entries, 1);
    assert_eq!(reopened.get(1, 0).map(|f| f.length), Some(1));
}

#[test]
fn stats_reports_the_compaction_trigger_without_enforcing_it() {
    let dir = TempDir::new("trigger");
    let path = dir.join("trigger.proofdb");
    let mut store = Store::open(&path).unwrap();
    for key in 0..4095u64 {
        assert!(store.add(key, fact(5, 40)).unwrap());
        assert!(store.add(key, fact(5, 90)).unwrap());
    }
    let below = store.stats();
    assert_eq!(below.dead_records, 4095);
    assert_eq!(below.entries, 4095);
    assert!(!below.compaction_due);
    assert!(store.add(4095, fact(5, 40)).unwrap());
    assert!(store.add(4095, fact(5, 90)).unwrap());
    let due = store.stats();
    assert_eq!(due.dead_records, 4096);
    assert_eq!(due.entries, 4096);
    assert!(due.compaction_due);
    assert_eq!(due.frames, 0);
    assert_eq!(due.bytes, 0);
    assert!(!path.exists());
    assert_eq!(store.get(4095, 80).map(|f| f.limit), Some(90));
}

#[test]
fn compaction_drops_dead_records_and_preserves_every_lookup() {
    let dir = TempDir::new("compact-live");
    let path = dir.join("compact.proofdb");
    let mut store = Store::open(&path).unwrap();
    let mut keys = Vec::new();
    for key in [0u64, 5, 9, u64::MAX] {
        keys.push(key);
    }
    assert!(store.add(0, fact(0, 0)).unwrap());
    assert!(store.add(5, fact(5, 40)).unwrap());
    assert!(store.add(5, fact(9, 80)).unwrap());
    assert!(store.add(5, fact(20, ANY)).unwrap());
    assert!(store.add(9, moved(1, 10, 99)).unwrap());
    assert!(store.add(u64::MAX, moved(0x36ca, 1023, 99)).unwrap());
    assert!(store.add(9, moved(1, 10, ANY)).unwrap());
    store.commit().unwrap();
    let before = store.stats();
    assert_eq!(before.records, 7);
    assert_eq!(before.entries, 6);
    assert_eq!(before.dead_records, 1);
    let mut before_lookups = Vec::new();
    for &key in &keys {
        for counter in [0u32, 40, 41, 80, 81, 99, 100, 1000, u32::MAX] {
            before_lookups.push((key, counter, store.get(key, counter)));
        }
    }

    let report = store.compact().unwrap();
    assert_eq!(report.entries, before.entries);
    assert_eq!(report.records_before, before.records);
    assert_eq!(report.records_after, before.entries);
    assert_eq!(report.dead_dropped, before.records - before.entries);
    assert_eq!(report.bytes_before, before.bytes);
    assert_eq!(report.bytes_after, fs::metadata(&path).unwrap().len());
    let after = store.stats();
    assert_eq!(after.entries, before.entries);
    assert_eq!(after.records, before.entries);
    assert_eq!(after.dead_records, 0);
    assert_eq!(after.frames, 1);
    assert_eq!(after.bytes, report.bytes_after);
    for &(key, counter, expected) in &before_lookups {
        assert_eq!(
            store.get(key, counter),
            expected,
            "key {key} counter {counter}"
        );
    }
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.stats().entries, before.entries);
    assert_eq!(reopened.stats().records, before.entries);
    assert_eq!(reopened.stats().dead_records, 0);
    for &(key, counter, expected) in &before_lookups {
        assert_eq!(
            reopened.get(key, counter),
            expected,
            "reopened key {key} counter {counter}"
        );
    }
}

#[test]
fn compaction_is_sorted_deterministic_and_independent_of_order() {
    let dir_a = TempDir::new("compact-a");
    let dir_b = TempDir::new("compact-b");
    let path_a = dir_a.join("order.proofdb");
    let path_b = dir_b.join("order.proofdb");

    let mut a = Store::open(&path_a).unwrap();
    for (key, value) in [
        (0, fact(0, 0)),
        (0, fact(2, 50)),
        (0, fact(1, 99)),
        (5, fact(4, 99)),
        (5, fact(4, ANY)),
        (9, fact(3, 70)),
        (9, fact(8, 80)),
        (u64::MAX, moved(0x36ca, 1023, ANY)),
    ] {
        let _ = a.add(key, value).unwrap();
    }
    a.commit().unwrap();

    let mut b = Store::open(&path_b).unwrap();
    for (key, value) in [
        (u64::MAX, moved(0x36ca, 1023, ANY)),
        (9, fact(8, 80)),
        (5, fact(4, ANY)),
        (0, fact(2, 50)),
        (9, fact(3, 70)),
        (0, fact(1, 99)),
        (5, fact(4, 99)),
        (0, fact(0, 0)),
    ] {
        let _ = b.add(key, value).unwrap();
    }
    b.commit().unwrap();

    let report_a = a.compact().unwrap();
    let report_b = b.compact().unwrap();
    assert_eq!(report_a.entries, 6);
    assert_eq!(report_b.entries, 6);
    let bytes_a = fs::read(&path_a).unwrap();
    let bytes_b = fs::read(&path_b).unwrap();
    assert_eq!(bytes_a, bytes_b);
    assert!(bytes_a.starts_with(&encode_header()));
    assert_eq!(bytes_a.len() as u64, report_a.bytes_after);

    let loaded = frame::load(&path_a).unwrap().unwrap();
    assert_eq!(loaded.frames, 1);
    assert_eq!(loaded.records.len(), 6);
    assert!(loaded.records.windows(2).all(
        |pair| sorted_live_key(pair[0].0, &pair[0].1) < sorted_live_key(pair[1].0, &pair[1].1)
    ));
    assert_eq!(loaded.records.first().unwrap().0, 0);
    assert_eq!(loaded.records.last().unwrap().0, u64::MAX);
}

#[test]
fn compaction_writes_chunks_at_most_the_frame_limit() {
    let dir = TempDir::new("compact-chunks");
    let target = dir.join("chunk.proofdb");
    let temp = dir.join("chunk.tmp");
    let entries: Vec<(u64, Fact)> = (0..5u64).map(|key| (key, fact(key as u32, 10))).collect();
    let (bytes, frames) = write_temp(&temp, &target, &entries, 2).unwrap();
    assert_eq!(frames, 3);
    assert_eq!(bytes, 12 + (12 + 40) + (12 + 40) + (12 + 20));
    let loaded = frame::load(&temp).unwrap().unwrap();
    assert_eq!(loaded.frames, 3);
    assert_eq!(loaded.records, entries);
    assert_eq!(loaded.bytes, bytes);
    fs::remove_file(&temp).unwrap();
    match write_temp(&temp, &target, &entries, 0) {
        Err(super::Error::FrameCount { count: 0, .. }) => {}
        other => panic!("expected FrameCount(0), got {other:?}"),
    }
    assert!(!temp.exists());
    match write_temp(&temp, &target, &entries, MAX_RECORDS + 1) {
        Err(super::Error::FrameCount { count, .. }) => assert_eq!(count, MAX_RECORDS + 1),
        other => panic!("expected FrameCount(max+1), got {other:?}"),
    }
    assert!(!temp.exists());
}

#[test]
fn stale_temps_are_ignored_by_load_and_removed_by_compaction() {
    let dir = TempDir::new("stale");
    let path = dir.join("db.proofdb");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(1, fact(1, 0)).unwrap());
    store.commit().unwrap();
    let stale_a = dir.join(".db.proofdb.123.456.tmp");
    let stale_b = dir.join(&format!(".db.proofdb.{}.2.tmp", std::process::id()));
    let unrelated = dir.join(".other.proofdb.1.2.tmp");
    let nonmatching = dir.join(".db.proofdb.bad.1.tmp");
    fs::write(&stale_a, b"garbage").unwrap();
    fs::write(&stale_b, b"garbage").unwrap();
    fs::write(&unrelated, b"keep").unwrap();
    fs::write(&nonmatching, b"keep").unwrap();

    let store = Store::open(&path).unwrap();
    assert_eq!(store.stats().entries, 1);
    assert_eq!(store.stats().bytes, 44);
    drop(store);

    let mut store = Store::open(&path).unwrap();
    store.compact().unwrap();
    assert!(!stale_a.exists());
    assert!(!stale_b.exists());
    assert!(unrelated.exists());
    assert!(nonmatching.exists());
    let leftovers: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.starts_with(".db.proofdb.") && name.ends_with(".tmp"))
        .collect();
    assert_eq!(leftovers, vec![".db.proofdb.bad.1.tmp".to_owned()]);
}

#[test]
fn failed_compaction_keeps_the_target_whole_and_removes_its_temp() {
    let dir = TempDir::new("compact-fail");
    let path = dir.join("db.proofdb");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(1, fact(1, 0)).unwrap());
    store.commit().unwrap();
    let old = fs::read(&path).unwrap();

    let blocking = dir.join(&format!(".db.proofdb.{}.1.tmp", std::process::id()));
    fs::create_dir(&blocking).unwrap();
    match store.compact() {
        Err(super::Error::Io {
            op: IoOp::CreateTemp,
            ..
        }) => {}
        other => panic!("expected CreateTemp Io error, got {other:?}"),
    }
    assert_eq!(fs::read(&path).unwrap(), old);
    assert_eq!(store.stats().bytes, old.len() as u64);
    fs::remove_dir(&blocking).unwrap();

    let store_path = path.clone();
    let mut bad_store = Store::open(&store_path).unwrap();
    {
        let bad = bad_store.live.get_mut(&1).unwrap();
        bad.push(Fact {
            m: Some(Move::default()),
            length: 1,
            limit: 1,
        });
    }
    bad_store.live_entries += 1;
    match bad_store.compact() {
        Err(super::Error::InvalidInputMove { .. }) => {}
        other => panic!("expected InvalidInputMove from encode, got {other:?}"),
    }
    assert_eq!(fs::read(&path).unwrap(), old);
    let leftovers: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.starts_with(".db.proofdb.") && name.ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty(), "temp leftovers: {leftovers:?}");
}

#[test]
fn compaction_includes_pending_entries_and_clears_them() {
    let dir = TempDir::new("compact-pending");
    let path = dir.join("pending.proofdb");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(1, fact(1, 0)).unwrap());
    store.commit().unwrap();
    let committed = store.stats();
    assert!(store.add(2, fact(2, 0)).unwrap());
    let report = store.compact().unwrap();
    assert_eq!(report.entries, 2);
    assert_eq!(report.records_before, 2);
    assert_eq!(report.records_after, 2);
    assert_eq!(report.dead_dropped, 0);
    assert_eq!(report.bytes_before, committed.bytes);
    assert!(store.pending.is_empty());
    let after = store.stats();
    assert_eq!(after.records, 2);
    assert_eq!(after.entries, 2);
    assert_eq!(after.ignored_tail_bytes, 0);
    let before_commit = fs::read(&path).unwrap();
    store.commit().unwrap();
    assert_eq!(fs::read(&path).unwrap(), before_commit);
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.stats().entries, 2);
    assert_eq!(reopened.get(1, 0).map(|f| f.length), Some(1));
    assert_eq!(reopened.get(2, 0).map(|f| f.length), Some(2));
}
