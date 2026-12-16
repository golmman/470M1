//! `db stats|verify|export|compact`: config tables and precedence, read-only
//! inspection, exact corruption offsets, compaction, export and failures.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use atomic_470m1::position;
use atomic_470m1::store::{ANY, Fact, Store};
use serde_json::{Value, json};

const MATE1: &str = "6rk/8/8/8/8/8/8/6QK w - - 0 1";
const M2: &str = "k7/8/8/8/8/7Q/8/K6R w - - 0 1";
const BMATE1: &str = "7k/8/8/8/8/6q1/8/6RK b - - 0 1";

static NEXT: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> TempDir {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("470m1-dbcmd-{}-{label}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        TempDir { path }
    }

    fn join(&self, name: impl AsRef<Path>) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_470MI"))
        .args(args)
        .output()
        .unwrap()
}

fn json_line(output: &Output) -> Value {
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str(line).ok())
        .unwrap_or_else(|| panic!("no JSON line in {stdout}"))
}

fn assert_ok(output: &Output, context: &str) -> Value {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{context}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    json_line(output)
}

fn path_str(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn header_only() -> Vec<u8> {
    let mut bytes = b"470M1PDB".to_vec();
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes
}

fn crc32c(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0x82F6_3B78 & mask);
        }
    }
    !crc
}

/// A one-record, one-frame database whose record is all-zero key with no
/// move, length 1 and limit 99.
fn one_record_db() -> Vec<u8> {
    let mut bytes = header_only();
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&20u32.to_le_bytes());
    let mut record = [0u8; 20];
    record[10..12].copy_from_slice(&1u16.to_le_bytes());
    record[12] = 99;
    record[13] = 1;
    let record_crc = crc32c(&record[..16]);
    record[16..20].copy_from_slice(&record_crc.to_le_bytes());
    bytes.extend_from_slice(&record);
    let frame_crc = crc32c(&bytes[12..]);
    bytes.extend_from_slice(&frame_crc.to_le_bytes());
    bytes
}

fn fix_record_crc(bytes: &mut [u8], record_offset: usize) {
    let crc = crc32c(&bytes[record_offset..record_offset + 16]);
    bytes[record_offset + 16..record_offset + 20].copy_from_slice(&crc.to_le_bytes());
}

fn fix_frame_crc(bytes: &mut [u8], frame_offset: usize, payload: usize) {
    let end = frame_offset + 8 + payload;
    let crc = crc32c(&bytes[frame_offset..end]);
    bytes[end..end + 4].copy_from_slice(&crc.to_le_bytes());
}

fn assert_corrupt(bytes: &mut Vec<u8>, label: &str, offset: &str, cause: &str) {
    let dir = TempDir::new(&format!("corrupt-{label}"));
    let db = dir.join("bad.proofdb");
    if label == "truncated-header" {
        bytes.truncate(7);
    }
    fs::write(&db, &*bytes).unwrap();
    let db_str = path_str(&db).to_owned();
    for command in ["stats", "verify", "compact"] {
        let out = run(&["db", command, &db_str, "--json"]);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(3), "{label} {command}: {stderr}");
        assert!(out.stdout.is_empty(), "{label} {command}: {stderr}");
        assert!(stderr.contains("proofdb"), "{label} {command}: {stderr}");
        assert!(stderr.contains(&db_str), "{label} {command}: {stderr}");
        assert!(stderr.contains(offset), "{label} {command}: {stderr}");
        assert!(stderr.contains(cause), "{label} {command}: {stderr}");
        assert!(
            stderr.contains("restore") || stderr.contains("upgrade"),
            "{label} {command}: {stderr}"
        );
        assert_eq!(fs::read(&db).unwrap(), *bytes, "{label} {command} bytes");
    }
    let out_path = dir.join("out.pvr");
    let out_str = path_str(&out_path).to_owned();
    let out = run(&[
        "db", "export", &db_str, MATE1, "--proofs", &out_str, "--json",
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(3), "{label} export: {stderr}");
    assert!(out.stdout.is_empty(), "{label} export: {stderr}");
    assert!(stderr.contains(offset), "{label} export: {stderr}");
    assert!(!out_path.exists(), "{label}: no export output on failure");
    assert_eq!(fs::read(&db).unwrap(), *bytes, "{label} export bytes");
}

#[test]
fn stats_and_verify_fields_text_and_read_only() {
    let dir = TempDir::new("stats");
    let db = dir.join("multi.proofdb");
    let mut store = Store::open(&db).unwrap();
    assert!(
        store
            .add(
                1,
                Fact {
                    m: None,
                    length: 0,
                    limit: ANY,
                },
            )
            .unwrap()
    );
    assert!(
        store
            .add(
                2,
                Fact {
                    m: None,
                    length: 5,
                    limit: 10,
                },
            )
            .unwrap()
    );
    store.commit().unwrap();
    assert!(
        store
            .add(
                2,
                Fact {
                    m: None,
                    length: 3,
                    limit: 10,
                },
            )
            .unwrap()
    );
    assert!(
        store
            .add(
                3,
                Fact {
                    m: None,
                    length: 1023,
                    limit: 99,
                },
            )
            .unwrap()
    );
    store.commit().unwrap();
    drop(store);

    let db_str = path_str(&db).to_owned();
    let before = fs::read(&db).unwrap();
    assert_eq!(before.len(), 116);

    let stats = assert_ok(&run(&["db", "stats", &db_str, "--json"]), "stats");
    assert_eq!(stats["version"], 1);
    assert_eq!(stats["entries"], 3);
    assert_eq!(stats["records"], 4);
    assert_eq!(stats["dead_records"], 1);
    assert_eq!(stats["live_keys"], 3);
    assert_eq!(stats["frames"], 2);
    assert_eq!(stats["bytes"], 116);
    assert_eq!(stats["length"], json!({"min": 0, "max": 1023}));
    assert_eq!(
        stats["limit"],
        json!({"min": 10, "max": u32::MAX, "any": 1})
    );
    assert_eq!(
        stats["health"],
        json!({"status": "ok", "ignored_tail_bytes": 0})
    );
    assert_eq!(stats["config"]["json"], true);
    assert_eq!(stats["config"]["log"], "info");
    assert_eq!(stats["config"]["path"], db_str);
    assert_eq!(fs::read(&db).unwrap(), before);

    let verify = assert_ok(&run(&["db", "verify", &db_str, "--json"]), "verify");
    assert_eq!(verify["ok"], true);
    assert_eq!(verify["version"], 1);
    assert_eq!(verify["entries"], 3);
    assert_eq!(verify["records"], 4);
    assert_eq!(verify["frames"], 2);
    assert_eq!(verify["bytes"], 116);
    assert_eq!(verify["ignored_tail_bytes"], 0);
    assert_eq!(
        verify["checks"],
        json!({"magic": true, "version": true, "frames": true, "records": true, "checksums": true})
    );
    assert_eq!(verify["config"]["path"], db_str);
    assert_eq!(fs::read(&db).unwrap(), before);

    for (command, needle) in [("stats", "entries=3"), ("verify", "ok version=1 entries=3")] {
        let out = run(&["db", command, &db_str]);
        assert_eq!(out.status.code(), Some(0));
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(text.lines().count(), 1, "{command} text: {text}");
        assert!(text.contains(needle), "{command} text: {text}");
        assert!(text.contains(&db_str), "{command} text: {text}");
        assert_eq!(fs::read(&db).unwrap(), before, "{command} unchanged");
    }

    // A torn tail is counted and leaves the live facts intact.
    let tail = dir.join("tail.proofdb");
    let mut tail_bytes = before.clone();
    tail_bytes.extend_from_slice(b"torn!");
    fs::write(&tail, &tail_bytes).unwrap();
    let tail_str = path_str(&tail).to_owned();
    let stats = assert_ok(&run(&["db", "stats", &tail_str, "--json"]), "tail stats");
    assert_eq!(stats["entries"], 3);
    assert_eq!(stats["bytes"], 121);
    assert_eq!(stats["health"]["ignored_tail_bytes"], 5);
    let verify = assert_ok(&run(&["db", "verify", &tail_str, "--json"]), "tail verify");
    assert_eq!(verify["ok"], true);
    assert_eq!(verify["bytes"], 121);
    assert_eq!(verify["ignored_tail_bytes"], 5);
    assert_eq!(fs::read(&tail).unwrap(), tail_bytes);

    // Header-only empty database: null ranges, zero counts, compact works.
    let empty = dir.join("empty.proofdb");
    fs::write(&empty, header_only()).unwrap();
    let empty_str = path_str(&empty).to_owned();
    let stats = assert_ok(&run(&["db", "stats", &empty_str, "--json"]), "empty stats");
    assert_eq!(stats["version"], 1);
    assert_eq!(stats["entries"], 0);
    assert_eq!(stats["records"], 0);
    assert_eq!(stats["dead_records"], 0);
    assert_eq!(stats["live_keys"], 0);
    assert_eq!(stats["frames"], 0);
    assert_eq!(stats["bytes"], 12);
    assert_eq!(stats["length"], json!({"min": null, "max": null}));
    assert_eq!(stats["limit"], json!({"min": null, "max": null, "any": 0}));
    assert_eq!(
        stats["health"],
        json!({"status": "ok", "ignored_tail_bytes": 0})
    );
    let verify = assert_ok(
        &run(&["db", "verify", &empty_str, "--json"]),
        "empty verify",
    );
    assert_eq!(verify["ok"], true);
    assert_eq!(verify["entries"], 0);
    assert_eq!(verify["frames"], 0);
    assert_eq!(verify["bytes"], 12);
    let compact = assert_ok(
        &run(&["db", "compact", &empty_str, "--json"]),
        "empty compact",
    );
    assert_eq!(compact["compacted"], true);
    assert_eq!(compact["entries"], 0);
    assert_eq!(compact["records_before"], 0);
    assert_eq!(compact["records_after"], 0);
    assert_eq!(compact["dead_dropped"], 0);
    assert_eq!(compact["bytes_before"], 12);
    assert_eq!(compact["bytes_after"], 12);
    assert_eq!(fs::read(&empty).unwrap(), header_only());
}

#[test]
fn verify_rejects_every_corruption_at_its_offset() {
    let base = one_record_db();
    assert_eq!(base.len(), 44);

    let mut bad = base.clone();
    bad[0] = b'X';
    assert_corrupt(&mut bad, "magic", "offset 0", "bad magic");

    let mut bad = base.clone();
    bad[8..10].copy_from_slice(&2u16.to_le_bytes());
    assert_corrupt(&mut bad, "version", "offset 8", "file version 2");

    let mut bad = base.clone();
    bad[10..12].copy_from_slice(&7u16.to_le_bytes());
    assert_corrupt(&mut bad, "header-reserved", "offset 10", "reserved");

    let mut bad = base.clone();
    bad[16..20].copy_from_slice(&0u32.to_le_bytes());
    assert_corrupt(&mut bad, "frame-length", "offset 12", "bad frame length");

    let mut bad = base.clone();
    bad[20] ^= 0xFF;
    assert_corrupt(
        &mut bad,
        "frame-checksum",
        "offset 12",
        "frame checksum mismatch",
    );

    let mut bad = base.clone();
    bad[20] ^= 0xFF;
    fix_frame_crc(&mut bad, 12, 20);
    assert_corrupt(
        &mut bad,
        "record-checksum",
        "offset 20",
        "record checksum mismatch",
    );

    let mut bad = base.clone();
    bad[20 + 13] = 2;
    fix_record_crc(&mut bad, 20);
    fix_frame_crc(&mut bad, 12, 20);
    assert_corrupt(&mut bad, "record-version", "offset 20", "record version 2");

    let mut bad = base.clone();
    bad[20 + 14] = 1;
    fix_record_crc(&mut bad, 20);
    fix_frame_crc(&mut bad, 12, 20);
    assert_corrupt(&mut bad, "record-reserved", "offset 20", "reserved");

    let mut bad = base.clone();
    bad[20 + 8..20 + 10].copy_from_slice(&0xFFFFu16.to_le_bytes());
    fix_record_crc(&mut bad, 20);
    fix_frame_crc(&mut bad, 12, 20);
    assert_corrupt(&mut bad, "record-move", "offset 20", "invalid record move");

    let mut bad = base.clone();
    bad[20 + 10..20 + 12].copy_from_slice(&1024u16.to_le_bytes());
    fix_record_crc(&mut bad, 20);
    fix_frame_crc(&mut bad, 12, 20);
    assert_corrupt(&mut bad, "record-length", "offset 20", "record length 1024");

    let mut bad = base.clone();
    bad[20 + 12] = 100;
    fix_record_crc(&mut bad, 20);
    fix_frame_crc(&mut bad, 12, 20);
    assert_corrupt(&mut bad, "record-limit", "offset 20", "record limit 100");

    let mut bad = base.clone();
    bad.truncate(7);
    assert_corrupt(
        &mut bad,
        "truncated-header",
        "offset 0",
        "header is 7 bytes",
    );
}

#[test]
fn config_tables_precedence_and_error_paths() {
    let dir = TempDir::new("config");
    let db = dir.join("c.proofdb");
    fs::write(&db, header_only()).unwrap();
    let db_str = path_str(&db).to_owned();
    let file = dir.join("db.toml");
    fs::write(&file, "[db.stats]\njson = true\n").unwrap();
    let file_str = path_str(&file).to_owned();

    // stats: default text, table json, flag json; table json=false overridden
    // by the flag.
    let out = run(&["db", "stats", &db_str]);
    assert_eq!(out.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&out.stdout).starts_with('{'));
    let json = assert_ok(
        &run(&["db", "stats", &db_str, "--config", &file_str]),
        "stats table json",
    );
    assert_eq!(json["config"]["json"], true);
    let json = assert_ok(
        &run(&["db", "stats", &db_str, "--json", "--config", &file_str]),
        "stats flag json",
    );
    assert_eq!(json["config"]["json"], true);
    let false_file = dir.join("false.toml");
    fs::write(&false_file, "[db.stats]\njson = false\n").unwrap();
    let json = assert_ok(
        &run(&[
            "db",
            "stats",
            &db_str,
            "--json",
            "--config",
            path_str(&false_file),
        ]),
        "stats flag beats false",
    );
    assert_eq!(json["config"]["json"], true);

    // verify and compact share the simple table shape.
    for command in ["verify", "compact"] {
        let file = dir.join(format!("{command}.toml"));
        fs::write(&file, format!("[db.{command}]\njson = true\n")).unwrap();
        let json = assert_ok(
            &run(&["db", command, &db_str, "--config", path_str(&file)]),
            command,
        );
        assert_eq!(json["config"]["json"], true, "{command}");
        assert_eq!(json["config"]["path"], db_str, "{command}");
    }

    // export: table proofs/attacker/json, flag beats each key, required proofs.
    let out_file = dir.join("from-table.pvr");
    let out_str = path_str(&out_file).to_owned();
    let export_toml = dir.join("export.toml");
    fs::write(
        &export_toml,
        format!("[db.export]\njson = true\nproofs = \"{out_str}\"\nattacker = \"black\"\n"),
    )
    .unwrap();
    let json = assert_ok(
        &run(&[
            "db",
            "export",
            &db_str,
            BMATE1,
            "--config",
            path_str(&export_toml),
        ]),
        "export table",
    );
    assert_eq!(json["config"]["json"], true);
    assert_eq!(json["config"]["proofs"], out_str);
    assert_eq!(json["config"]["attacker"], "black");
    assert_eq!(json["config"]["path"], db_str);
    assert_eq!(json["config"]["log"], "info");

    let flag_file = dir.join("flag.pvr");
    let flag_str = path_str(&flag_file).to_owned();
    let json = assert_ok(
        &run(&[
            "db",
            "export",
            &db_str,
            MATE1,
            "--proofs",
            &flag_str,
            "--attacker",
            "white",
            "--config",
            path_str(&export_toml),
        ]),
        "export flags beat table",
    );
    assert_eq!(json["config"]["proofs"], flag_str);
    assert_eq!(json["config"]["attacker"], "white");

    // Missing proofs after config resolution, bad FEN, bad attacker flags.
    let out = run(&["db", "export", &db_str, MATE1, "--json"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let out = run(&[
        "db",
        "export",
        &db_str,
        "not a fen",
        "--proofs",
        &flag_str,
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let out = run(&[
        "db",
        "export",
        &db_str,
        MATE1,
        "--proofs",
        &flag_str,
        "--attacker",
        "red",
    ]);
    assert_eq!(out.status.code(), Some(2));
    let bad_attacker = dir.join("bad-attacker.toml");
    fs::write(&bad_attacker, "[db.export]\nattacker = \"red\"\n").unwrap();
    let out = run(&[
        "db",
        "export",
        &db_str,
        MATE1,
        "--proofs",
        &flag_str,
        "--config",
        path_str(&bad_attacker),
    ]);
    assert_eq!(out.status.code(), Some(2));

    // Unknown keys, bad value types and unknown tables are exit 2.
    let bad_configs = [
        ("[db.stats]\nfoo = 1\n", "foo"),
        ("[db.verify]\nfoo = 1\n", "foo"),
        ("[db.compact]\nfoo = 1\n", "foo"),
        ("[db.export]\nfoo = 1\n", "foo"),
        ("[db.export]\nproofs = 5\n", "proofs"),
        ("[db.export]\njson = \"yes\"\n", "json"),
        ("[db.stats]\njson = \"yes\"\n", "json"),
        ("[db.nope]\njson = true\n", "nope"),
    ];
    for (index, (contents, key)) in bad_configs.into_iter().enumerate() {
        let path = dir.join(format!("bad-{index}.toml"));
        fs::write(&path, contents).unwrap();
        let command = if contents.contains("export") {
            vec!["db", "export", &db_str, MATE1, "--proofs", &flag_str]
        } else if contents.contains("verify") {
            vec!["db", "verify", &db_str]
        } else if contents.contains("compact") {
            vec!["db", "compact", &db_str]
        } else {
            vec!["db", "stats", &db_str]
        };
        let mut args = command;
        args.extend(["--config", path_str(&path)]);
        let out = run(&args);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{contents}: {stderr}");
        assert!(stderr.contains(key), "{contents}: {stderr}");
    }
}

#[test]
fn db_path_errors_are_typed_exit_two_or_three() {
    let dir = TempDir::new("paths");
    let missing = dir.join("missing.proofdb");
    let missing_str = path_str(&missing).to_owned();
    let dir_str = path_str(&dir.path).to_owned();
    for command in ["stats", "verify", "compact"] {
        for target in [&missing_str, &dir_str] {
            let out = run(&["db", command, target, "--json"]);
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{command}: {stderr}");
            assert!(out.stdout.is_empty());
            assert!(stderr.contains(target), "{command}: {stderr}");
            assert!(stderr.contains("database"), "{command}: {stderr}");
        }
    }
    assert!(!missing.exists(), "a missing path is never created");

    let out_path = dir.join("out.pvr");
    let out_str = path_str(&out_path).to_owned();
    for target in [&missing_str, &dir_str] {
        let out = run(&[
            "db", "export", target, MATE1, "--proofs", &out_str, "--json",
        ]);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(!out_path.exists());
    }
    assert!(!missing.exists());
}

#[test]
fn compact_preserves_every_live_fact_and_failure_leaves_target_whole() {
    let dir = TempDir::new("compact");
    let db = dir.join("multi.proofdb");
    let mut store = Store::open(&db).unwrap();
    store
        .add(
            1,
            Fact {
                m: None,
                length: 0,
                limit: ANY,
            },
        )
        .unwrap();
    store
        .add(
            2,
            Fact {
                m: None,
                length: 5,
                limit: 10,
            },
        )
        .unwrap();
    store.commit().unwrap();
    store
        .add(
            2,
            Fact {
                m: None,
                length: 3,
                limit: 10,
            },
        )
        .unwrap();
    store
        .add(
            3,
            Fact {
                m: None,
                length: 1023,
                limit: 99,
            },
        )
        .unwrap();
    store.commit().unwrap();
    let mut tail = fs::read(&db).unwrap();
    tail.extend_from_slice(b"junk");
    fs::write(&db, &tail).unwrap();
    drop(store);

    let keys = [
        (1u64, 0u32),
        (1, 99),
        (2, 10),
        (2, 11),
        (3, 0),
        (3, 99),
        (4, 0),
    ];
    let lookups_before: Vec<Option<Fact>> = {
        let store = Store::open(&db).unwrap();
        keys.iter().map(|&(k, c)| store.get(k, c)).collect()
    };
    let db_str = path_str(&db).to_owned();
    let report = assert_ok(&run(&["db", "compact", &db_str, "--json"]), "compact");
    assert_eq!(report["compacted"], true);
    assert_eq!(report["entries"], 3);
    assert_eq!(report["records_before"], 4);
    assert_eq!(report["records_after"], 3);
    assert_eq!(report["dead_dropped"], 1);
    assert_eq!(report["bytes_before"], tail.len() as u64);
    assert_eq!(report["bytes_after"], 84);
    assert_eq!(
        report["records_before"].as_u64().unwrap(),
        report["records_after"].as_u64().unwrap() + report["dead_dropped"].as_u64().unwrap()
    );
    assert_eq!(report["entries"], report["records_after"]);
    let bytes_after = fs::read(&db).unwrap();
    assert_eq!(bytes_after.len(), 84);
    assert_eq!(report["bytes_after"], bytes_after.len() as u64);
    let store = Store::open(&db).unwrap();
    let lookups_after: Vec<Option<Fact>> = keys.iter().map(|&(k, c)| store.get(k, c)).collect();
    assert_eq!(lookups_before, lookups_after);
    let stats = store.stats();
    assert_eq!(stats.dead_records, 0);
    assert_eq!(stats.frames, 1);
    assert_eq!(stats.ignored_tail_bytes, 0);

    // A compact failure leaves the target whole: a file name near NAME_MAX
    // makes the same-directory temporary name too long.
    let long_name = format!("{}.proofdb", "x".repeat(240));
    let long_path = dir.join(&long_name);
    let whole = one_record_db();
    fs::write(&long_path, &whole).unwrap();
    let out = run(&["db", "compact", path_str(&long_path), "--json"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(3), "{stderr}");
    assert!(out.stdout.is_empty(), "{stderr}");
    assert!(stderr.contains("proofdb"), "{stderr}");
    assert_eq!(fs::read(&long_path).unwrap(), whole);
    let leftovers: Vec<String> = fs::read_dir(&dir.path)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

#[test]
fn export_round_trips_and_leaves_database_unchanged() {
    let dir = TempDir::new("export");
    let db = dir.join("m2.proofdb");
    let db_str = path_str(&db).to_owned();
    let cold = run(&[
        "prove",
        M2,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--json",
        "--db",
        &db_str,
    ]);
    let cold = assert_ok(&cold, "cold");
    assert_eq!(cold["found"], true);
    let added = cold["db"]["entries_added"].as_u64().unwrap();
    assert!(added > 0);

    let db_before = fs::read(&db).unwrap();
    let stats_before = assert_ok(&run(&["db", "stats", &db_str, "--json"]), "stats");
    let pvr = dir.join("m2.pvr");
    let pvr_str = path_str(&pvr).to_owned();
    let json = assert_ok(
        &run(&["db", "export", &db_str, M2, "--proofs", &pvr_str, "--json"]),
        "export",
    );
    assert_eq!(json["written"], true);
    assert_eq!(json["path"], pvr_str);
    assert_eq!(json["header"]["root"], M2);
    assert!(json["header"]["attacker"].is_null());
    assert_eq!(json["header"]["tablebases"], 0);
    assert_eq!(json["header"]["moves"], 2);
    assert_eq!(json["header"]["positions"], 1);
    assert!(json["entries_used"].as_u64().unwrap() > 0);
    assert!(json["entries_used"].as_u64().unwrap() <= added);
    assert_eq!(json["config"]["path"], db_str);
    assert_eq!(json["config"]["proofs"], pvr_str);
    assert_eq!(json["config"]["attacker"], Value::Null);
    assert_eq!(fs::read(&db).unwrap(), db_before);
    let stats_after = assert_ok(&run(&["db", "stats", &db_str, "--json"]), "stats");
    assert_eq!(stats_before, stats_after);

    let bytes = fs::read(&pvr).unwrap();
    assert_eq!(
        atomic_470m1_check::check_proof("db-export", &bytes)["valid"],
        true
    );
    let (header, _) = atomic_470m1::format::decode(&bytes)
        .unwrap()
        .expect("a compact proof");
    assert_eq!(header.root, M2);
    assert_eq!(header.moves, 2);
    assert_eq!(header.positions, 1);

    // Text is one line, with the same written proof.
    let text_pvr = dir.join("text.pvr");
    let text_str = path_str(&text_pvr).to_owned();
    let out = run(&["db", "export", &db_str, M2, "--proofs", &text_str]);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(text.contains("wrote"), "{text}");
    assert!(text.contains("entries_used="), "{text}");
    assert_eq!(fs::read(&text_pvr).unwrap(), bytes);

    // Compaction preserves export bytes and lookups.
    assert_ok(&run(&["db", "compact", &db_str, "--json"]), "compact");
    let db_after_compact = fs::read(&db).unwrap();
    let after_pvr = dir.join("after.pvr");
    let after_str = path_str(&after_pvr).to_owned();
    let json_after = assert_ok(
        &run(&[
            "db", "export", &db_str, M2, "--proofs", &after_str, "--json",
        ]),
        "export after compact",
    );
    assert_eq!(json_after["entries_used"], json["entries_used"]);
    assert_eq!(fs::read(&after_pvr).unwrap(), bytes);

    // --attacker white is the side to move; black is honoured and fails the
    // walk for this white win without writing OUT.
    let white = dir.join("white.pvr");
    let white_str = path_str(&white).to_owned();
    let json = assert_ok(
        &run(&[
            "db",
            "export",
            &db_str,
            M2,
            "--proofs",
            &white_str,
            "--attacker",
            "white",
            "--json",
        ]),
        "white attacker",
    );
    assert!(json["header"]["attacker"].is_null());
    assert_eq!(fs::read(&white).unwrap(), bytes);
    let black = dir.join("black.pvr");
    let black_str = path_str(&black).to_owned();
    let out = run(&[
        "db",
        "export",
        &db_str,
        M2,
        "--proofs",
        &black_str,
        "--attacker",
        "black",
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(3));
    assert!(out.stdout.is_empty());
    assert!(!black.exists());
    assert_eq!(fs::read(&db).unwrap(), db_after_compact);
}

#[test]
fn export_failures_leave_out_and_database_unchanged() {
    let dir = TempDir::new("export-fail");
    let db = dir.join("db.proofdb");
    let empty = dir.join("empty.proofdb");
    fs::write(&empty, header_only()).unwrap();
    let empty_before = fs::read(&empty).unwrap();
    let empty_str = path_str(&empty).to_owned();
    let out_path = dir.join("out.pvr");
    let out_str = path_str(&out_path).to_owned();

    // Missing entry: walk error, OUT absent, database unchanged.
    let out = run(&[
        "db", "export", &empty_str, M2, "--proofs", &out_str, "--json",
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(3), "{stderr}");
    assert!(out.stdout.is_empty());
    assert!(!out_path.exists(), "{stderr}");
    assert_eq!(fs::read(&empty).unwrap(), empty_before);

    // Existing OUT stays byte-identical on a failed walk.
    fs::write(&out_path, b"old bytes").unwrap();
    let out = run(&[
        "db", "export", &empty_str, M2, "--proofs", &out_str, "--json",
    ]);
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(fs::read(&out_path).unwrap(), b"old bytes");
    assert_eq!(fs::read(&empty).unwrap(), empty_before);

    // --proofs checked before walking: directory or missing parent is exit 2.
    let out = run(&[
        "db",
        "export",
        &empty_str,
        M2,
        "--proofs",
        path_str(&dir.path),
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(2));
    let missing_parent = dir.join("nope").join("out.pvr");
    let out = run(&[
        "db",
        "export",
        &empty_str,
        M2,
        "--proofs",
        path_str(&missing_parent),
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(!missing_parent.exists());

    // A wrong stored move (an illegal move bits entry) is a typed walk
    // error and never yields a proof; the database stays unchanged.
    let root = position(M2).unwrap();
    let illegal = atomic_470m1::board::Move::from_bits(56 << 6);
    assert!(!root.legal_moves().contains(&illegal));
    let mut store = Store::open(&db).unwrap();
    store
        .add(
            root.hash(),
            Fact {
                m: Some(illegal),
                length: 1,
                limit: ANY,
            },
        )
        .unwrap();
    store.commit().unwrap();
    drop(store);
    let db_before = fs::read(&db).unwrap();
    let db_str = path_str(&db).to_owned();
    let bad_pvr = dir.join("wrong.pvr");
    let bad_str = path_str(&bad_pvr).to_owned();
    let out = run(&["db", "export", &db_str, M2, "--proofs", &bad_str, "--json"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(3), "{stderr}");
    assert!(stderr.contains("not legal"), "{stderr}");
    assert!(!bad_pvr.exists());
    assert_eq!(fs::read(&db).unwrap(), db_before);

    // A stale fact whose limit is below the root's counter is not returned:
    // the walk fails with a missing move, not a wrong win.
    let stale = dir.join("stale.proofdb");
    let mut store = Store::open(&stale).unwrap();
    store
        .add(
            root.hash(),
            Fact {
                m: None,
                length: 1,
                limit: 0,
            },
        )
        .unwrap();
    store.commit().unwrap();
    drop(store);
    let stale_fen = "k7/8/8/8/8/7Q/8/K6R w - - 5 3";
    let stale_pvr = dir.join("stale.pvr");
    let out = run(&[
        "db",
        "export",
        path_str(&stale),
        stale_fen,
        "--proofs",
        path_str(&stale_pvr),
        "--json",
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(3), "{stderr}");
    assert!(stderr.contains("no winning move recorded"), "{stderr}");
    assert!(!stale_pvr.exists());
}
