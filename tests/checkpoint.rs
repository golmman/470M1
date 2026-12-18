//! Checkpoint flags, configuration, exact identity, recovery, validation and
//! crash-safe generation handling through the CLI.

#![cfg(unix)]

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

const CORE: &str = "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1";
const MATE1: &str = "6rk/8/8/8/8/8/8/6QK w - - 0 1";
const MATE1B: &str = "6rk/8/8/8/8/8/8/5Q1K w - - 0 1";

static NEXT: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> TempDir {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "470m1-checkpoint-{}-{label}-{id}",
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

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn prove_json(args: &[&str]) -> Value {
    let output = run(args);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{args:?}: {}",
        stderr(&output)
    );
    json_line(&output)
}

fn compare_counters(a: &Value, b: &Value) {
    for key in [
        "found",
        "mate",
        "nodes",
        "child_evals",
        "expansions",
        "root",
        "stop",
        "memo_hits",
        "memo_lookups",
    ] {
        assert_eq!(a.get(key), b.get(key), "counter {key}");
    }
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
    fn wait_file(&mut self, path: &Path, timeout: Duration) {
        let started = Instant::now();
        while !path.is_file() {
            if let Some(status) = self.child.try_wait().unwrap() {
                panic!("process exited early with {status} before {path:?}");
            }
            assert!(
                started.elapsed() < timeout,
                "timed out waiting for {path:?}"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn signal(&self, signal: &str) {
        let status = Command::new("kill")
            .args([&format!("-{signal}"), &self.child.id().to_string()])
            .status()
            .unwrap();
        assert!(status.success());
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
            thread::sleep(Duration::from_millis(10));
        }
    }
}

#[test]
fn checkpoint_flags_config_and_errors() {
    let dir = TempDir::new("config");
    let cp = dir.join("cp.bin");
    let cp_str = cp.to_str().unwrap();
    let json = prove_json(&[
        "prove",
        MATE1,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--json",
        "--checkpoint",
        cp_str,
        "--checkpoint-seconds",
        "2.5",
    ]);
    assert_eq!(json["config"]["checkpoint"], cp_str);
    assert_eq!(json["config"]["checkpoint_seconds"], 2.5);
    assert_eq!(json["config"]["resume"], Value::Null);

    let file = dir.join("ckpt.toml");
    fs::write(
        &file,
        format!("[prove]\ncheckpoint = \"{cp_str}\"\ncheckpoint_seconds = 3.5\n"),
    )
    .unwrap();
    let json = prove_json(&[
        "prove",
        MATE1,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--json",
        "--config",
        file.to_str().unwrap(),
    ]);
    assert_eq!(json["config"]["checkpoint"], cp_str);
    assert_eq!(json["config"]["checkpoint_seconds"], 3.5);

    for bad in [
        vec!["--checkpoint-seconds", "0"],
        vec!["--checkpoint-seconds", "-1"],
        vec!["--checkpoint-seconds", "NaN"],
        vec!["--checkpoint-seconds", "x"],
        vec!["--checkpoint", cp_str, "--threads", "2"],
        vec!["--resume", cp_str, "--threads", "2"],
    ] {
        let mut args = vec!["prove", MATE1, "--guide", "hand", "--json"];
        args.extend(bad.iter().copied());
        let output = run(&args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{bad:?}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("error: "),
            "{bad:?}: {}",
            stderr(&output)
        );
    }
    let bad_file = dir.join("bad.toml");
    fs::write(&bad_file, "[prove]\ncheckpoint_seconds = -1\n").unwrap();
    let output = run(&[
        "prove",
        MATE1,
        "--guide",
        "hand",
        "--config",
        bad_file.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("checkpoint_seconds"));
}

fn core_args<'a>(extra: &'a [&'a str], proof: &'a str) -> Vec<&'a str> {
    let mut args = vec![
        "prove",
        CORE,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--memory",
        "8",
        "--seconds",
        "30",
        "--json",
        "--proofs",
        proof,
    ];
    args.extend(extra.iter().copied());
    args
}

#[test]
fn checkpointed_uninterrupted_matches_unchecked_and_proof() {
    let dir = TempDir::new("identity");
    let base_proof = dir.join("base.pvr");
    let cp_proof = dir.join("cp.pvr");
    let cp = dir.join("cp.bin");
    let cp2 = dir.join("cp2.bin");
    let base = prove_json(&core_args(&[], base_proof.to_str().unwrap()));
    let cp_json = prove_json(&core_args(
        &[
            "--checkpoint",
            cp.to_str().unwrap(),
            "--checkpoint-seconds",
            "0.05",
        ],
        cp_proof.to_str().unwrap(),
    ));
    compare_counters(&base, &cp_json);
    assert_eq!(fs::read(&base_proof).unwrap(), fs::read(&cp_proof).unwrap());
    assert!(
        cp_json["checkpoint"]["generation"].as_u64().unwrap() >= 2,
        "expected multiple generations: {}",
        cp_json["checkpoint"]
    );
    assert_eq!(cp_json["checkpoint"]["recovered"], false);

    // Logging and a longer interval leave the same counters and proof bytes.
    let quiet_proof = dir.join("quiet.pvr");
    let cp2_json = prove_json(&core_args(
        &[
            "--checkpoint",
            cp2.to_str().unwrap(),
            "--checkpoint-seconds",
            "1000",
            "-q",
        ],
        quiet_proof.to_str().unwrap(),
    ));
    compare_counters(&base, &cp2_json);
    assert_eq!(
        fs::read(&base_proof).unwrap(),
        fs::read(&quiet_proof).unwrap()
    );
}

#[test]
fn stop_and_resume_continues_the_same_trajectory() {
    let dir = TempDir::new("stop-resume");
    let base_proof = dir.join("base.pvr");
    let base = prove_json(&core_args(&[], base_proof.to_str().unwrap()));

    let cp = dir.join("cp.bin");
    let first_proof = dir.join("first.pvr");
    let checkpoint_args = [
        "--checkpoint",
        cp.to_str().unwrap(),
        "--checkpoint-seconds",
        "0.05",
    ];
    let args = core_args(&checkpoint_args, first_proof.to_str().unwrap());
    let mut running = spawn(&args);
    running.wait_file(&cp, Duration::from_secs(10));
    running.signal("TERM");
    let output = running.finish(Duration::from_secs(10));
    let text = stderr(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    let first = json_line(&output);
    assert_eq!(first["stop"], "interrupted", "{first}");
    assert_eq!(first["interrupted"], true, "{first}");
    assert!(!first_proof.exists(), "no proof is written without a win");
    assert!(
        first["checkpoint"]["generation"].as_u64().unwrap() >= 1,
        "{first}"
    );

    let resumed_proof = dir.join("resumed.pvr");
    let resumed = prove_json(&[
        "prove",
        CORE,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--memory",
        "8",
        "--seconds",
        "30",
        "--json",
        "--proofs",
        resumed_proof.to_str().unwrap(),
        "--resume",
        cp.to_str().unwrap(),
    ]);
    compare_counters(&base, &resumed);
    assert_eq!(resumed["checkpoint"]["resumed"], true);
    assert!(resumed["checkpoint"]["generation"].as_u64().unwrap() >= 1);
    assert_eq!(
        fs::read(&base_proof).unwrap(),
        fs::read(&resumed_proof).unwrap()
    );
}

#[test]
fn torn_tail_recovers_previous_generation_and_crash_debris_is_ignored() {
    let dir = TempDir::new("torn");
    let base_proof = dir.join("base.pvr");
    let cp_proof = dir.join("cp.pvr");
    let cp = dir.join("cp.bin");
    let base = prove_json(&core_args(&[], base_proof.to_str().unwrap()));
    let cp_json = prove_json(&core_args(
        &[
            "--checkpoint",
            cp.to_str().unwrap(),
            "--checkpoint-seconds",
            "0.05",
        ],
        cp_proof.to_str().unwrap(),
    ));
    compare_counters(&base, &cp_json);
    let prev = dir.join("cp.bin.prev");
    assert!(prev.is_file(), "a previous generation should exist");
    assert!(
        cp_json["checkpoint"]["generation"].as_u64().unwrap() >= 2,
        "{}",
        cp_json["checkpoint"]
    );
    // Crash debris next to the checkpoint is ignored.
    fs::write(dir.join(".cp.bin.ckpt.999.0.tmp"), b"partial write").unwrap();
    let bytes = fs::read(&cp).unwrap();
    fs::write(&cp, &bytes[..bytes.len() / 2]).unwrap();

    let resumed_proof = dir.join("resumed.pvr");
    let resumed = prove_json(&[
        "prove",
        CORE,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--memory",
        "8",
        "--seconds",
        "30",
        "--json",
        "--proofs",
        resumed_proof.to_str().unwrap(),
        "--resume",
        cp.to_str().unwrap(),
    ]);
    compare_counters(&base, &resumed);
    assert_eq!(resumed["checkpoint"]["recovered"], true, "{resumed}");
    assert!(
        resumed["checkpoint"]["recovered_tail_bytes"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert_eq!(
        fs::read(&base_proof).unwrap(),
        fs::read(&resumed_proof).unwrap()
    );
}

#[test]
fn checkpoint_mismatches_and_corruption_are_typed_usage_errors() {
    let dir = TempDir::new("mismatch");
    let cp = dir.join("cp.bin");
    let cp_str = cp.to_str().unwrap();
    let cp_json = prove_json(&[
        "prove",
        CORE,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--memory",
        "8",
        "--evals",
        "100000",
        "--json",
        "--checkpoint",
        cp_str,
        "--checkpoint-seconds",
        "0.001",
    ]);
    assert_eq!(cp_json["stop"], "evals", "{cp_json}");
    let valid = fs::read(&cp).unwrap();

    let base = |extra: &[&str]| {
        let mut args = vec![
            "prove",
            CORE,
            "--guide",
            "hand",
            "--threads",
            "1",
            "--json",
            "--resume",
            cp_str,
        ];
        args.extend(extra.iter().copied());
        let output = run(&args);
        (output.status.code(), stderr(&output))
    };
    for (extra, needle) in [
        (
            vec!["--memory", "8", "--evals", "100000", "--seed", "7"],
            "checkpoint mismatch on seed",
        ),
        (
            vec!["--memory", "16", "--evals", "100000"],
            "checkpoint mismatch on memory",
        ),
        (
            vec!["--memory", "8", "--evals", "200000"],
            "checkpoint mismatch on eval limit",
        ),
    ] {
        let (code, text) = base(&extra);
        assert_eq!(code, Some(2), "{extra:?}: {text}");
        assert!(text.contains(needle), "{extra:?}: {text}");
        assert!(
            text.contains("use the same") || text.contains("resume the same"),
            "{extra:?}: {text}"
        );
    }

    // Wrong guide.
    let output = run(&[
        "prove",
        CORE,
        "--guide",
        "none",
        "--threads",
        "1",
        "--memory",
        "8",
        "--evals",
        "100000",
        "--json",
        "--resume",
        cp_str,
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("checkpoint mismatch on guide"),
        "{}",
        stderr(&output)
    );

    // Wrong root.
    let output = run(&[
        "prove",
        MATE1,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--memory",
        "8",
        "--json",
        "--resume",
        cp_str,
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("checkpoint mismatch on root position"));

    // Wrong db setting.
    let db = dir.join("other.proofdb");
    let output = run(&[
        "prove",
        CORE,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--memory",
        "8",
        "--evals",
        "100000",
        "--json",
        "--resume",
        cp_str,
        "--db",
        db.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("checkpoint mismatch on db"));

    // Bad version, magic and an interior checksum.
    let bad = dir.join("bad.bin");
    let mut bytes = valid.clone();
    bytes[8] = 9;
    fs::write(&bad, &bytes).unwrap();
    let out = Command::new(bin())
        .args([
            "prove",
            CORE,
            "--guide",
            "hand",
            "--threads",
            "1",
            "--memory",
            "8",
            "--evals",
            "100000",
            "--json",
            "--resume",
            bad.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("version 9"), "{}", stderr(&out));

    let mut bytes = valid.clone();
    bytes[0] ^= 1;
    fs::write(&bad, &bytes).unwrap();
    let out = Command::new(bin())
        .args([
            "prove",
            CORE,
            "--guide",
            "hand",
            "--threads",
            "1",
            "--memory",
            "8",
            "--evals",
            "100000",
            "--json",
            "--resume",
            bad.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("bad magic"), "{}", stderr(&out));

    let mut bytes = valid.clone();
    let at = bytes.len() / 2;
    bytes[at] ^= 0x55;
    fs::write(&bad, &bytes).unwrap();
    let out = Command::new(bin())
        .args([
            "prove",
            CORE,
            "--guide",
            "hand",
            "--threads",
            "1",
            "--memory",
            "8",
            "--evals",
            "100000",
            "--json",
            "--resume",
            bad.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("checksum mismatch"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn db_prefix_is_required_and_extra_facts_are_ignored() {
    let dir = TempDir::new("db-prefix");
    let db = dir.join("run.proofdb");
    let db_str = db.to_str().unwrap();
    let cp = dir.join("cp.bin");
    let cp_str = cp.to_str().unwrap();
    let seed = prove_json(&[
        "prove",
        MATE1,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--json",
        "--db",
        db_str,
    ]);
    assert_eq!(seed["found"], true);
    let want = prove_json(&[
        "prove",
        CORE,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--memory",
        "8",
        "--evals",
        "100000",
        "--json",
        "--db",
        db_str,
        "--checkpoint",
        cp_str,
        "--checkpoint-seconds",
        "0.001",
    ]);
    let saved_db = dir.join("saved.proofdb");
    fs::copy(&db, &saved_db).unwrap();

    // Adding more facts after the checkpoint must not change the resumed
    // trajectory: the saved committed prefix fixes the warm snapshot.
    let extra = prove_json(&[
        "prove",
        MATE1B,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--json",
        "--db",
        db_str,
    ]);
    assert_eq!(extra["found"], true);
    let resumed = prove_json(&[
        "prove",
        CORE,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--memory",
        "8",
        "--evals",
        "100000",
        "--json",
        "--db",
        db_str,
        "--resume",
        cp_str,
    ]);
    compare_counters(&want, &resumed);
    assert_eq!(resumed["checkpoint"]["resumed"], true);

    // A database that lost the recorded committed prefix is refused.
    fs::remove_file(&db).unwrap();
    let output = run(&[
        "prove",
        CORE,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--memory",
        "8",
        "--evals",
        "100000",
        "--json",
        "--db",
        db_str,
        "--resume",
        cp_str,
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("checkpoint database prefix"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn model_checkpoint_preserves_memo_and_digest_mismatches() {
    let data_ready = cfg!(feature = "bundled-data")
        || (Path::new("data/model.json").is_file() && Path::new("data/network.nnue").is_file());
    if !data_ready {
        return;
    }
    let dir = TempDir::new("model");
    let want = prove_json(&[
        "prove",
        CORE,
        "--threads",
        "1",
        "--memory",
        "8",
        "--evals",
        "60000",
        "--json",
    ]);
    let cp = dir.join("model.bin");
    let cp_str = cp.to_str().unwrap();
    let got = prove_json(&[
        "prove",
        CORE,
        "--threads",
        "1",
        "--memory",
        "8",
        "--evals",
        "60000",
        "--json",
        "--checkpoint",
        cp_str,
        "--checkpoint-seconds",
        "0.001",
    ]);
    compare_counters(&want, &got);
    assert!(got["memo_lookups"].as_u64().unwrap() > 0, "{got}");
    assert!(
        got["checkpoint"]["generation"].as_u64().unwrap() >= 1,
        "{got}"
    );

    let first_proof = dir.join("first.pvr");
    let mut running = spawn(&[
        "prove",
        CORE,
        "--threads",
        "1",
        "--memory",
        "8",
        "--evals",
        "60000",
        "--json",
        "--proofs",
        first_proof.to_str().unwrap(),
        "--checkpoint",
        cp_str,
        "--checkpoint-seconds",
        "0.001",
    ]);
    fs::remove_file(&cp).unwrap();
    let _ = fs::remove_file(dir.join("model.bin.prev"));
    running.wait_file(&cp, Duration::from_secs(10));
    running.signal("TERM");
    let output = running.finish(Duration::from_secs(10));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let resumed = prove_json(&[
        "prove",
        CORE,
        "--threads",
        "1",
        "--memory",
        "8",
        "--evals",
        "60000",
        "--json",
        "--resume",
        cp_str,
    ]);
    compare_counters(&want, &resumed);

    // A changed model file has another digest and is refused by name.
    let copy = dir.join("model-copy.json");
    let mut text = fs::read("data/model.json").unwrap();
    text.push(b'\n');
    fs::write(&copy, text).unwrap();
    let output = run(&[
        "prove",
        CORE,
        "--threads",
        "1",
        "--memory",
        "8",
        "--evals",
        "60000",
        "--json",
        "--resume",
        cp_str,
        "--model",
        copy.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("checkpoint mismatch on model digest"),
        "{}",
        stderr(&output)
    );
}
