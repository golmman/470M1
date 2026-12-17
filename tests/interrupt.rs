//! `prove` interrupts: SIGINT/SIGTERM stop gracefully and drain the database,
//! kill -9 leaves committed state and proofs intact, live `db stats` works
//! during a run, and a partial result carries stop, fills and DB state.

#![cfg(unix)]

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const MATE1: &str = "6rk/8/8/8/8/8/8/6QK w - - 0 1";

static NEXT: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> TempDir {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "470m1-interrupt-{}-{label}-{id}",
            std::process::id()
        ));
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

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_470MI")
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().unwrap()
}

fn json_line(output: &Output) -> Value {
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str(line).ok())
        .unwrap_or_else(|| panic!("no JSON line in {stdout}"))
}

fn db_verify(db: &str) -> Value {
    let output = run(&["db", "verify", db, "--json"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "db verify: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let row = json_line(&output);
    assert_eq!(row["ok"], true, "{row}");
    row
}

fn db_stats(db: &str) -> Value {
    let output = run(&["db", "stats", db, "--json"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "db stats: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let row = json_line(&output);
    assert_eq!(row["health"]["status"], "ok", "{row}");
    row
}

struct Running {
    child: Child,
    stdout: thread::JoinHandle<Vec<u8>>,
    stderr: thread::JoinHandle<Vec<u8>>,
}

fn spawn(args: &[&str]) -> Running {
    let mut child = Command::new(bin())
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let out = thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut reader = stdout;
        reader.read_to_end(&mut bytes).unwrap();
        bytes
    });
    let err = thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut reader = stderr;
        reader.read_to_end(&mut bytes).unwrap();
        bytes
    });
    Running {
        child,
        stdout: out,
        stderr: err,
    }
}

impl Running {
    fn signal(&self, signal: &str) {
        let status = Command::new("kill")
            .args([&format!("-{signal}"), &self.child.id().to_string()])
            .status()
            .unwrap();
        assert!(status.success(), "kill -{signal} failed");
    }

    fn wait_for_file(&mut self, path: &Path, timeout: Duration) {
        let started = Instant::now();
        while !path.is_file() {
            if let Some(status) = self.child.try_wait().unwrap() {
                panic!("process exited early with {status} before {path:?} appeared");
            }
            assert!(
                started.elapsed() < timeout,
                "timed out waiting for {path:?}"
            );
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn finish(mut self, timeout: Duration) -> Output {
        let started = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                let stdout = self.stdout.join().unwrap();
                let stderr = self.stderr.join().unwrap();
                return Output {
                    status,
                    stdout,
                    stderr,
                };
            }
            if started.elapsed() > timeout {
                let _ = self.child.kill();
                let _ = self.child.wait();
                panic!("process did not exit within {timeout:?}");
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}

#[test]
fn signals_stop_gracefully_and_drain_the_database() {
    for signal in ["INT", "TERM"] {
        for threads in [None, Some("1")] {
            let dir = TempDir::new(&format!("{signal}-{}", threads.unwrap_or("all")));
            let db = dir.join("run.proofdb");
            let proofs = dir.join("run.pvr");
            let db_str = db.to_str().unwrap();
            let proofs_str = proofs.to_str().unwrap();
            let mut args = vec![
                "prove",
                START,
                "--guide",
                "hand",
                "--seconds",
                "60",
                "--progress-seconds",
                "0.05",
                "--db",
                db_str,
                "--proofs",
                proofs_str,
                "--json",
            ];
            if let Some(threads) = threads {
                args.extend(["--threads", threads]);
            }
            let mut running = spawn(&args);
            running.wait_for_file(&db, Duration::from_secs(5));
            // Let the writer commit at least one frame and the search continue.
            thread::sleep(Duration::from_millis(150));
            running.signal(signal);
            let output = running.finish(Duration::from_secs(10));
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(0), "{stderr}");
            let json = json_line(&output);
            assert_eq!(json["found"], false, "{json}");
            assert_eq!(json["interrupted"], true, "{json}");
            assert_eq!(json["stop"], "interrupted", "{json}");
            assert!(json["root"].is_array(), "{json}");
            assert!(json["table_fill"].as_f64().is_some(), "{json}");
            assert!(json["proofs_fill"].as_f64().is_some(), "{json}");
            assert!(json.get("iteration").is_some(), "{json}");
            assert!(
                stderr
                    .lines()
                    .last()
                    .is_some_and(|line| line.contains(" stop interrupted")),
                "{stderr}"
            );
            assert!(!proofs.exists(), "no proof is written without a win");
            let verify = db_verify(db_str);
            assert_eq!(verify["ignored_tail_bytes"], 0, "{verify}");
            let stats = db_stats(db_str);
            let added = json["db"]["entries_added"].as_u64().unwrap();
            assert_eq!(stats["records"], added, "{stats} {json}");
            assert_eq!(stats["entries"], json["db"]["entries"], "{stats} {json}");
            assert_eq!(stats["bytes"], json["db"]["bytes"], "{stats} {json}");
        }
    }
}

#[test]
fn a_pre_existing_proof_is_untouched_by_an_interrupt() {
    let dir = TempDir::new("proof-untouched");
    let proofs = dir.join("keep.pvr");
    fs::write(&proofs, b"old proof bytes").unwrap();
    let db = dir.join("run.proofdb");
    let db_str = db.to_str().unwrap();
    let proofs_str = proofs.to_str().unwrap();
    let mut running = spawn(&[
        "prove",
        START,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--seconds",
        "60",
        "--db",
        db_str,
        "--proofs",
        proofs_str,
        "--json",
    ]);
    running.wait_for_file(&db, Duration::from_secs(5));
    running.signal("INT");
    let output = running.finish(Duration::from_secs(10));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(fs::read(&proofs).unwrap(), b"old proof bytes");
    db_verify(db_str);
}

#[test]
fn kill_during_a_run_leaves_the_database_and_earlier_proof_intact() {
    let dir = TempDir::new("kill");
    let db = dir.join("run.proofdb");
    let proofs = dir.join("run.pvr");
    let db_str = db.to_str().unwrap();
    let proofs_str = proofs.to_str().unwrap();
    let first = run(&[
        "prove",
        MATE1,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--db",
        db_str,
        "--proofs",
        proofs_str,
        "--json",
    ]);
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let proof_bytes = fs::read(&proofs).unwrap();
    let before = db_stats(db_str);
    let before_bytes = before["bytes"].as_u64().unwrap();

    let mut running = spawn(&[
        "prove",
        START,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--seconds",
        "60",
        "--db",
        db_str,
        "--proofs",
        proofs_str,
        "--json",
    ]);
    // Wait until a new frame is committed, then kill hard.
    let started = Instant::now();
    loop {
        if fs::metadata(&db).is_ok_and(|meta| meta.len() > before_bytes) {
            break;
        }
        if let Some(status) = running.child.try_wait().unwrap() {
            panic!("process exited early with {status}");
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "no new frame committed before timeout"
        );
        thread::sleep(Duration::from_millis(20));
    }
    let _ = running.child.kill();
    let killed = running.finish(Duration::from_secs(5));
    assert!(!killed.status.success(), "kill -9 must not exit 0");

    assert_eq!(fs::read(&proofs).unwrap(), proof_bytes);
    let leftovers: Vec<_> = fs::read_dir(&dir.path)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
    let verify = db_verify(db_str);
    assert!(verify["ok"] == true);
    let stats = db_stats(db_str);
    assert!(
        stats["entries"].as_u64().unwrap() >= before["entries"].as_u64().unwrap(),
        "{stats} {before}"
    );

    // A following run opens, appends and verifies; the earlier proof still checks.
    let after = run(&[
        "prove",
        MATE1,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--db",
        db_str,
        "--proofs",
        proofs_str,
        "--json",
    ]);
    assert_eq!(
        after.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&after.stderr)
    );
    let after_json = json_line(&after);
    assert_eq!(after_json["found"], true);
    assert_eq!(fs::read(&proofs).unwrap(), proof_bytes);
    let verify = db_verify(db_str);
    assert_eq!(verify["ignored_tail_bytes"], 0, "{verify}");
}

#[test]
fn live_db_stats_is_healthy_during_a_run() {
    let dir = TempDir::new("live");
    let db = dir.join("run.proofdb");
    let db_str = db.to_str().unwrap();
    let mut running = spawn(&[
        "prove",
        START,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--seconds",
        "60",
        "--progress-seconds",
        "0.05",
        "--db",
        db_str,
        "--json",
    ]);
    running.wait_for_file(&db, Duration::from_secs(5));
    let before = db_stats(db_str);
    assert_eq!(before["health"]["status"], "ok");
    assert!(before["entries"].as_u64().unwrap() > 0);

    running.signal("INT");
    let output = running.finish(Duration::from_secs(10));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    let json = json_line(&output);
    assert_eq!(json["stop"], "interrupted", "{json}");
    assert!(stderr.contains("db facts_added "), "{stderr}");
    assert!(stderr.contains(" entries "), "{stderr}");
    assert!(stderr.contains(" bytes "), "{stderr}");
    assert!(
        stderr
            .lines()
            .any(|line| line.contains(" stop interrupted")),
        "{stderr}"
    );
    let after = db_stats(db_str);
    let verify = db_verify(db_str);
    assert_eq!(verify["ignored_tail_bytes"], 0, "{verify}");
    assert_eq!(after["entries"], json["db"]["entries"], "{json}");
    assert_eq!(after["records"], json["db"]["entries_added"], "{json}");
    assert_eq!(after["bytes"], json["db"]["bytes"], "{json}");
}
