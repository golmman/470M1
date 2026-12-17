use super::*;
use crate::board::Move;
use crate::store::{Error, Store};
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(1);

fn temp_path(label: &str) -> PathBuf {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("470m1-coord-{}-{label}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir.join("db.proofdb")
}

fn fact(length: u32, limit: u32) -> Fact {
    Fact {
        m: None,
        length,
        limit,
    }
}

#[test]
fn batch_commits_at_the_record_limit_or_after_the_wait() {
    let mut batch = Batch::new(2, Duration::from_millis(100));
    let start = Instant::now();
    assert_eq!(batch.timeout(start), None);
    batch.note(start);
    assert!(!batch.due(start));
    assert_eq!(batch.timeout(start), Some(Duration::from_millis(100)));
    batch.note(start + Duration::from_millis(1));
    assert!(batch.due(start + Duration::from_millis(1)));
    batch.reset();
    batch.note(start + Duration::from_secs(1));
    assert!(!batch.due(start + Duration::from_millis(1099)));
    assert!(batch.due(start + Duration::from_millis(1100)));
}

#[test]
fn coordinator_commits_batches_at_the_record_limit_and_drains() {
    let path = temp_path("batches");
    let opened = Coordinator::open_with(
        &path,
        Policy {
            records: 2,
            wait: Duration::from_secs(60),
        },
    )
    .unwrap();
    assert_eq!(opened.entries_loaded, 0);
    assert!(opened.snapshot.is_empty());
    let coordinator = opened.coordinator;
    coordinator.add(1, fact(2, 99));
    let stats = coordinator.inspect();
    assert_eq!((stats.entries, stats.frames, stats.bytes), (1, 0, 0));
    coordinator.add(2, fact(2, 99));
    let stats = coordinator.inspect();
    assert_eq!((stats.entries, stats.frames), (2, 1));
    assert!(stats.bytes > 0);
    coordinator.add(3, fact(2, 99));
    let stats = coordinator.inspect();
    assert_eq!((stats.entries, stats.frames), (3, 1));
    let report = coordinator.finish();
    assert!(report.error.is_none());
    assert_eq!(report.entries_added, 3);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.stats().entries, 3);
    assert_eq!(store.get(1, 0), Some(fact(2, 99)));
    assert_eq!(store.get(3, 0), Some(fact(2, 99)));
}

#[test]
fn an_empty_database_creates_no_file_on_finish() {
    let path = temp_path("empty");
    let opened = Coordinator::open(&path).unwrap();
    let report = opened.coordinator.finish();
    assert!(report.error.is_none());
    assert_eq!(report.entries_added, 0);
    assert!(!path.exists());
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn a_failed_commit_sets_failed_and_reports_a_typed_error() {
    let path = temp_path("failure");
    let opened = Coordinator::open_with(
        &path,
        Policy {
            records: 1,
            wait: Duration::from_secs(60),
        },
    )
    .unwrap();
    fs::create_dir(&path).unwrap();
    let coordinator = opened.coordinator;
    coordinator.add(1, fact(2, 99));
    let _ = coordinator.inspect();
    assert!(coordinator.failed());
    let report = coordinator.finish();
    assert!(matches!(report.error, Some(Error::Io { .. })));
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn a_store_error_preserves_earlier_committed_frames() {
    let path = temp_path("earlier");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(1, fact(2, 99)).unwrap());
    store.commit().unwrap();
    drop(store);
    let opened = Coordinator::open(&path).unwrap();
    assert_eq!(opened.entries_loaded, 1);
    let coordinator = opened.coordinator;
    coordinator.add(2, fact(2000, 99));
    let _ = coordinator.inspect();
    assert!(coordinator.failed());
    let report = coordinator.finish();
    assert!(matches!(
        report.error,
        Some(Error::InvalidInputLength { .. })
    ));
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.stats().entries, 1);
    assert_eq!(reopened.get(1, 0), Some(fact(2, 99)));
    assert_eq!(reopened.get(2, 0), None);
    let _ = fs::remove_file(&path);
    let _ = fs::remove_dir(path.parent().unwrap());
}

#[test]
fn auto_compaction_follows_the_dead_record_trigger() {
    let path = temp_path("compact");
    let mut store = Store::open(&path).unwrap();
    for key in 0..4096u64 {
        assert!(store.add(key, fact(2, 99)).unwrap());
        assert!(store.add(key, fact(1, 99)).unwrap());
    }
    store.commit().unwrap();
    let before = store.stats();
    assert!(before.compaction_due);
    assert_eq!(before.entries, 4096);
    drop(store);
    let opened = Coordinator::open(&path).unwrap();
    assert!(opened.compacted);
    assert_eq!(opened.entries_loaded, 4096);
    assert_eq!(opened.snapshot.entries(), 4096);
    let report = opened.coordinator.finish();
    assert!(report.error.is_none());
    let after = Store::open(&path).unwrap();
    assert_eq!(after.stats().entries, 4096);
    assert_eq!(after.stats().dead_records, 0);
    assert!(after.stats().bytes < before.bytes);
    assert_eq!(after.get(0, 0), Some(fact(1, 99)));
    let _ = fs::remove_file(&path);
    let _ = fs::remove_dir(path.parent().unwrap());
}

#[test]
fn raw_keys_zero_and_max_survive_the_snapshot_lookup() {
    let path = temp_path("rawkeys");
    let mut store = Store::open(&path).unwrap();
    assert!(store.add(0, fact(5, 40)).unwrap());
    assert!(store.add(0, fact(5, 90)).unwrap());
    assert!(store.add(u64::MAX, fact(3, 20)).unwrap());
    assert!(
        store
            .add(
                u64::MAX,
                Fact {
                    m: Some(Move::from_bits(0x0123)),
                    length: 1,
                    limit: crate::store::ANY,
                }
            )
            .unwrap()
    );
    let snapshot = Snapshot::from_store(&store);
    for key in [0, u64::MAX, 7] {
        for counter in [0, 20, 50, 90, 1000] {
            assert_eq!(snapshot.get(key, counter), store.get(key, counter));
        }
    }
    let _ = fs::remove_file(&path);
    let _ = fs::remove_dir(path.parent().unwrap());
}

#[test]
fn add_batch_commits_each_batch_as_one_frame_and_drains() {
    let path = temp_path("added-batch");
    let opened = Coordinator::open_with(
        &path,
        Policy {
            records: 1000,
            wait: Duration::from_secs(60),
        },
    )
    .unwrap();
    let coordinator = opened.coordinator;
    coordinator.add_batch(vec![(1, fact(2, 99)), (2, fact(3, 99))]);
    let stats = coordinator.inspect();
    assert_eq!((stats.entries, stats.records, stats.frames), (2, 2, 1));
    assert!(stats.bytes > 0);
    // A dominated duplicate in a later batch is not added or recorded.
    coordinator.add_batch(vec![(1, fact(3, 99)), (3, fact(4, 99))]);
    let stats = coordinator.inspect();
    assert_eq!((stats.entries, stats.records, stats.frames), (3, 3, 2));
    let report = coordinator.finish();
    assert!(report.error.is_none());
    assert_eq!(report.entries_added, 3);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.stats().entries, 3);
    assert_eq!(store.stats().frames, 2);
    assert_eq!(store.get(1, 0), Some(fact(2, 99)));
    assert_eq!(store.get(3, 0), Some(fact(4, 99)));
    let _ = fs::remove_file(&path);
    let _ = fs::remove_dir(path.parent().unwrap());
}

#[test]
fn live_counts_follow_commits_and_finish() {
    let path = temp_path("live");
    let opened = Coordinator::open_with(
        &path,
        Policy {
            records: 2,
            wait: Duration::from_secs(60),
        },
    )
    .unwrap();
    let live = opened.coordinator.live();
    assert_eq!((live.entries(), live.bytes()), (0, 0));
    let coordinator = opened.coordinator;
    coordinator.add(1, fact(2, 99));
    let _ = coordinator.inspect();
    assert_eq!(live.entries(), 0, "uncommitted facts are not live counts");
    coordinator.add(2, fact(2, 99));
    let _ = coordinator.inspect();
    let entries = live.entries();
    let bytes = live.bytes();
    assert_eq!(entries, 2);
    assert!(bytes > 0);
    let report = coordinator.finish();
    assert!(report.error.is_none());
    let store = Store::open(&path).unwrap();
    assert_eq!(live.entries(), store.stats().entries);
    assert_eq!(live.bytes(), store.stats().bytes);
    let _ = fs::remove_file(&path);
    let _ = fs::remove_dir(path.parent().unwrap());
}
