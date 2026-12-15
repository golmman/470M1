//! `prove --db`: CLI/config surface, cold adds, warm reads, no-hit identity,
//! mismatched entries, threaded writes and failure exits.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use atomic_470m1::position;
use atomic_470m1::store::{ANY, Fact, Store};
use serde_json::Value;

const MATE1: &str = "6rk/8/8/8/8/8/8/6QK w - - 0 1";
const M2: &str = "k7/8/8/8/8/7Q/8/K6R w - - 0 1";
const OVER: &str = "4k3/8/8/8/8/8/4P3/4K3 w - - 100 80";
const STRONG: &str = "rnbq1b1r/pp1p1kpp/2p1pp1n/8/3PP1P1/2N2N2/PPP2P1P/R1BQKB1R w KQ - 0 1";

static NEXT: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> TempDir {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("470m1-proofdb-{}-{label}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        TempDir { path }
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

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_470MI"))
        .args(args)
        .output()
        .unwrap()
}

fn prove(fen: &str, extra: &[&str]) -> Output {
    let mut args = vec!["prove", fen];
    args.extend(extra);
    run(&args)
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

#[test]
fn db_flag_and_config_precedence_and_errors() {
    let dir = TempDir::new("surface");
    let db = dir.join("flag.proofdb");
    let db_str = path_str(&db).to_owned();

    let out = prove(
        MATE1,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &db_str,
        ],
    );
    let json = assert_ok(&out, "flag db");
    assert_eq!(json["config"]["db"], db_str);
    let fields = [
        "path",
        "entries_loaded",
        "entries_added",
        "entries_used",
        "lookups",
        "hits",
        "root_lookups",
        "root_hits",
        "inner_lookups",
        "inner_hits",
        "ignored_tail_bytes",
        "compacted",
    ];
    for field in fields {
        assert!(json["db"].get(field).is_some(), "missing db.{field}");
    }
    assert_eq!(json["db"]["path"], db_str);

    let file = dir.join("db.toml");
    fs::write(&file, format!("[prove]\ndb = \"{}\"\n", db_str)).unwrap();
    let out = prove(
        MATE1,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--evals",
            "1000",
            "--json",
            "--config",
            path_str(&file),
        ],
    );
    let json = assert_ok(&out, "toml db");
    assert_eq!(json["config"]["db"], db_str);
    assert!(db.exists());

    let other = dir.join("flag-wins.proofdb");
    let other_str = path_str(&other).to_owned();
    let out = prove(
        MATE1,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &other_str,
            "--config",
            path_str(&file),
        ],
    );
    let json = assert_ok(&out, "flag beats file");
    assert_eq!(json["config"]["db"], other_str);

    // Defaults are null, JSON `db` is null, text has no `db=` while absent.
    let out = prove(
        MATE1,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--evals",
            "1000",
            "--json",
        ],
    );
    let json = assert_ok(&out, "no db json");
    assert_eq!(json["config"]["db"], Value::Null);
    assert_eq!(json["db"], Value::Null);
    let out = prove(MATE1, &["--guide", "hand", "--threads", "1"]);
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!text.contains("db="), "{text}");
    let out = prove(
        MATE1,
        &["--guide", "hand", "--threads", "1", "--db", &db_str],
    );
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains(&format!("db={db_str}")), "{text}");

    // Bad TOML value.
    let bad = dir.join("bad.toml");
    fs::write(&bad, "[prove]\ndb = 5\n").unwrap();
    let out = run(&[
        "prove",
        MATE1,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--config",
        path_str(&bad),
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("db"));

    // Missing parent and directory targets are usage errors before search.
    let missing = dir.join("missing").join("db.proofdb");
    let missing_str = path_str(&missing).to_owned();
    let out = prove(
        MATE1,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &missing_str,
        ],
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let dir_str = path_str(&dir.path).to_owned();
    let out = prove(
        MATE1,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &dir_str,
        ],
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());

    // A corrupt existing database is a typed exit 3.
    let corrupt = dir.join("corrupt.proofdb");
    fs::write(&corrupt, b"garbage").unwrap();
    let corrupt_str = path_str(&corrupt).to_owned();
    let out = prove(
        MATE1,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &corrupt_str,
        ],
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(3), "{stderr}");
    assert!(out.stdout.is_empty());
    assert!(stderr.contains("proofdb"), "{stderr}");
    assert!(stderr.contains(&corrupt_str), "{stderr}");
    assert!(stderr.contains("offset 0"), "{stderr}");
    assert!(stderr.contains("restore"), "{stderr}");
    assert_eq!(fs::read(&corrupt).unwrap(), b"garbage");

    // No `--db` leaves an existing file untouched.
    let marker = dir.join("marker.proofdb");
    fs::write(&marker, b"keep").unwrap();
    let out = prove(MATE1, &["--guide", "hand", "--threads", "1", "--json"]);
    assert_ok(&out, "no db");
    assert_eq!(fs::read(&marker).unwrap(), b"keep");
}

#[test]
fn cold_run_adds_and_no_win_creates_no_file() {
    let dir = TempDir::new("cold");
    let db = dir.join("cold.proofdb");
    let db_str = path_str(&db).to_owned();
    let proofs = dir.join("cold.pvr");
    let proofs_str = path_str(&proofs).to_owned();
    let out = prove(
        MATE1,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &db_str,
            "--proofs",
            &proofs_str,
        ],
    );
    let json = assert_ok(&out, "cold add");
    assert_eq!(json["found"], true);
    assert_eq!(json["db"]["entries_loaded"], 0);
    let added = json["db"]["entries_added"].as_u64().unwrap();
    assert!(added >= 1);
    assert_eq!(json["db"]["entries_used"], 0);
    assert_eq!(json["db"]["root_lookups"], 1);
    assert_eq!(json["db"]["root_hits"], 0);
    assert_eq!(json["db"]["lookups"], 1);
    assert_eq!(json["db"]["hits"], 0);
    assert_eq!(json["db"]["compacted"], false);
    assert_eq!(json["db"]["ignored_tail_bytes"], 0);
    assert!(db.exists());
    let store = Store::open(&db).unwrap();
    assert_eq!(store.stats().entries, added);
    assert_eq!(store.stats().dead_records, 0);
    let bytes = fs::read(&proofs).unwrap();
    assert_eq!(
        atomic_470m1_check::check_proof("cold-mate1", &bytes)["valid"],
        true
    );

    let nowin = dir.join("nowin.proofdb");
    let nowin_str = path_str(&nowin).to_owned();
    let out = prove(
        OVER,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &nowin_str,
        ],
    );
    let json = assert_ok(&out, "no win");
    assert_eq!(json["found"], false);
    assert_eq!(json["db"]["entries_added"], 0);
    assert!(!nowin.exists(), "the first commit creates the file");
}

#[test]
fn warm_hits_export_and_mismatched_entries() {
    let dir = TempDir::new("warm");
    let db = dir.join("warm.proofdb");
    let db_str = path_str(&db).to_owned();
    let cold = prove(
        M2,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &db_str,
        ],
    );
    let cold_json = assert_ok(&cold, "cold prefill");
    let added = cold_json["db"]["entries_added"].as_u64().unwrap();
    assert!(added > 0);

    let proofs = dir.join("warm.pvr");
    let proofs_str = path_str(&proofs).to_owned();
    let out = prove(
        M2,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &db_str,
            "--proofs",
            &proofs_str,
        ],
    );
    let json = assert_ok(&out, "warm run");
    assert_eq!(json["found"], true);
    assert_eq!(json["db"]["entries_loaded"], added);
    assert_eq!(json["db"]["root_lookups"], 1);
    assert_eq!(json["db"]["root_hits"], 1);
    assert_eq!(json["db"]["entries_added"], 0);
    assert!(json["db"]["hits"].as_u64().unwrap() >= 1);
    assert!(json["db"]["entries_used"].as_u64().unwrap() >= 1);
    assert_eq!(
        json["db"]["lookups"].as_u64().unwrap(),
        json["db"]["root_lookups"].as_u64().unwrap()
            + json["db"]["inner_lookups"].as_u64().unwrap()
    );
    assert_eq!(
        json["db"]["hits"].as_u64().unwrap(),
        json["db"]["root_hits"].as_u64().unwrap() + json["db"]["inner_hits"].as_u64().unwrap()
    );
    let bytes = fs::read(&proofs).unwrap();
    assert_eq!(
        atomic_470m1_check::check_proof("warm-m2", &bytes)["valid"],
        true
    );

    // No-hit identity: empty and unrelated prefilled databases keep the
    // one-thread counters and .pvr bytes of no database.
    let plain_pvr = dir.join("plain.pvr");
    let plain_pvr_str = path_str(&plain_pvr).to_owned();
    let plain = prove(
        MATE1,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--proofs",
            &plain_pvr_str,
        ],
    );
    let plain_json = assert_ok(&plain, "no database");
    let plain_bytes = fs::read(&plain_pvr).unwrap();
    let empty_db = dir.join("empty.proofdb");
    let empty_db_str = path_str(&empty_db).to_owned();
    let empty_pvr = dir.join("empty.pvr");
    let empty_pvr_str = path_str(&empty_pvr).to_owned();
    let empty = prove(
        MATE1,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &empty_db_str,
            "--proofs",
            &empty_pvr_str,
        ],
    );
    let empty_json = assert_ok(&empty, "empty database");
    assert_eq!(fs::read(&empty_pvr).unwrap(), plain_bytes);
    for field in ["mate", "nodes", "child_evals", "expansions", "found"] {
        assert_eq!(empty_json[field], plain_json[field], "empty {field}");
    }
    assert_eq!(empty_json["db"]["inner_lookups"], 0);

    let unrelated_pvr = dir.join("unrelated.pvr");
    let unrelated_pvr_str = path_str(&unrelated_pvr).to_owned();
    let unrelated = prove(
        MATE1,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &db_str,
            "--proofs",
            &unrelated_pvr_str,
        ],
    );
    let unrelated_json = assert_ok(&unrelated, "unrelated database");
    assert_eq!(fs::read(&unrelated_pvr).unwrap(), plain_bytes);
    for field in ["mate", "nodes", "child_evals", "expansions", "found"] {
        assert_eq!(
            unrelated_json[field], plain_json[field],
            "unrelated {field}"
        );
    }
    assert_eq!(unrelated_json["db"]["hits"], 0);
    assert_eq!(unrelated_json["db"]["entries_used"], 0);
    assert!(unrelated_json["db"]["inner_lookups"].as_u64().unwrap() > 0);

    // A mismatched entry (a wrong move) never yields an accepted proof.
    let strong_db = dir.join("strong.proofdb");
    let strong_db_str = path_str(&strong_db).to_owned();
    assert_ok(
        &prove(
            STRONG,
            &[
                "--guide",
                "hand",
                "--threads",
                "1",
                "--json",
                "--db",
                &strong_db_str,
            ],
        ),
        "strong cold",
    );
    let mismatch = dir.join("mismatch.proofdb");
    let root = position(STRONG).unwrap();
    let cold_store = Store::open(&strong_db).unwrap();
    let winning = cold_store
        .get(root.hash(), root.halfmoves())
        .and_then(|fact| fact.m)
        .expect("the cold run recorded the root move");
    let wrong = root
        .legal_moves()
        .into_iter()
        .find(|&m| m != winning)
        .expect("a second legal move");
    let mut store = Store::open(&mismatch).unwrap();
    assert!(
        store
            .add(
                root.hash(),
                Fact {
                    m: Some(wrong),
                    length: 1,
                    limit: ANY,
                },
            )
            .unwrap()
    );
    store.commit().unwrap();
    let mismatch_str = path_str(&mismatch).to_owned();
    let bad_pvr = dir.join("bad.pvr");
    let bad_pvr_str = path_str(&bad_pvr).to_owned();
    let out = prove(
        STRONG,
        &[
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--db",
            &mismatch_str,
            "--proofs",
            &bad_pvr_str,
        ],
    );
    if out.status.code() == Some(0) {
        let bytes = fs::read(&bad_pvr).expect("the mismatched run wrote a proof");
        assert_eq!(
            atomic_470m1_check::check_proof("mismatch-strong", &bytes)["valid"],
            false,
            "a mismatched entry yielded an accepted proof"
        );
    } else {
        assert_eq!(out.status.code(), Some(3));
        assert!(out.stdout.is_empty());
        assert!(
            !bad_pvr.exists(),
            "no proof written from a mismatched entry"
        );
    }
}

#[test]
fn threaded_stress_and_commit_failure() {
    let dir = TempDir::new("threads");
    for repeat in 0..4 {
        let db = dir.join(&format!("threads-{repeat}.proofdb"));
        let db_str = path_str(&db).to_owned();
        let proofs = dir.join(&format!("threads-{repeat}.pvr"));
        let proofs_str = path_str(&proofs).to_owned();
        let out = prove(
            M2,
            &[
                "--guide",
                "hand",
                "--threads",
                "4",
                "--json",
                "--db",
                &db_str,
                "--proofs",
                &proofs_str,
            ],
        );
        let json = assert_ok(&out, "threaded");
        assert_eq!(json["found"], true);
        let added = json["db"]["entries_added"].as_u64().unwrap();
        assert!(added > 0);
        let store = Store::open(&db).unwrap();
        assert_eq!(store.stats().entries, added);
        assert_eq!(store.stats().records, added);
        let bytes = fs::read(&proofs).unwrap();
        assert_eq!(
            atomic_470m1_check::check_proof("threaded-m2", &bytes)["valid"],
            true
        );
    }

    // A failing commit exits 3 before any result or proof is written.
    if Path::new("/proc").is_dir() {
        let failing = format!("/proc/470m1-plan4-{}.proofdb", std::process::id());
        let target = dir.join("failed.pvr");
        fs::write(&target, b"old").unwrap();
        let target_str = path_str(&target).to_owned();
        let out = prove(
            MATE1,
            &[
                "--guide",
                "hand",
                "--threads",
                "1",
                "--json",
                "--db",
                &failing,
                "--proofs",
                &target_str,
            ],
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(3), "{stderr}");
        assert!(out.stdout.is_empty(), "{stderr}");
        assert!(stderr.starts_with("error: proofdb "), "{stderr}");
        assert!(stderr.contains("retry") || stderr.contains("permissions"));
        assert_eq!(fs::read(&target).unwrap(), b"old");
    }
}
