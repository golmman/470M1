//! F4's logging: levels, the final summary, stderr-only progress, and
//! trajectory neutrality. stdout stays the result.

use std::fs;
use std::process::{Command, Output};

const CORE: &str = "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1";
const EASY: &str = "rnbq1b1r/pp1p1kpp/2p1pp1n/8/3PP1P1/2N2N2/PPP2P1P/R1BQKB1R w KQ - 0 1";
const DEEP: &str = "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1";
const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const MATE1: &str = "6rk/8/8/8/8/8/8/6QK w - - 0 1";

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_470MI"))
        .args(args)
        .output()
        .unwrap()
}

fn tmp(name: &str) -> String {
    format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"))
}

fn json_line(output: &Output) -> serde_json::Value {
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str(line).ok())
        .unwrap_or_else(|| panic!("no JSON line in {stdout}"))
}

fn config_of(args: &[&str]) -> serde_json::Value {
    let output = run(args);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    json_line(&output)["config"].clone()
}

#[test]
fn every_log_source_lands_in_the_config() {
    let debug = config_of(&[
        "prove", MATE1, "--guide", "hand", "--json", "--log", "debug",
    ]);
    assert_eq!(debug["log"], "debug");
    let quiet = config_of(&["prove", MATE1, "--guide", "hand", "--json", "-q"]);
    assert_eq!(quiet["log"], "error");
    let verbose = config_of(&["prove", MATE1, "--guide", "hand", "--json", "-v"]);
    assert_eq!(verbose["log"], "debug");

    let file = tmp("logging-file.toml");
    fs::write(&file, "[log]\nlevel = \"warn\"\n").unwrap();
    let from_file = config_of(&[
        "prove", MATE1, "--guide", "hand", "--json", "--config", &file,
    ]);
    assert_eq!(from_file["log"], "warn");
    let overridden = config_of(&[
        "prove", MATE1, "--guide", "hand", "--json", "--log", "info", "--config", &file,
    ]);
    assert_eq!(overridden["log"], "info");

    // `check`, `line` and `bench` show the same level, though they log no
    // progress.
    let check = config_of(&["check", "tests/fixtures/proofs/m2.pvr", "--log", "debug"]);
    assert_eq!(check["log"], "debug");
    let line = config_of(&["line", "tests/fixtures/proofs/m2.pvr", "--log", "debug"]);
    assert_eq!(line["log"], "debug");
}

#[test]
fn bad_log_values_and_flag_conflicts_are_usage_errors() {
    for args in [
        vec!["prove", CORE, "--log", "trace"],
        vec!["prove", CORE, "--log"],
    ] {
        let output = run(&args);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.contains("--log"), "{args:?}: {stderr}");
    }

    let file = tmp("logging-bad.toml");
    fs::write(&file, "[log]\nlevel = \"trace\"\n").unwrap();
    let output = run(&["prove", CORE, "--evals", "10", "--config", &file]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("level"), "{stderr}");

    for args in [
        vec!["prove", CORE, "--log", "debug", "-q"],
        vec!["prove", CORE, "--log", "debug", "-v"],
        vec!["prove", CORE, "-q", "-v"],
    ] {
        let output = run(&args);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.starts_with("error: "), "{args:?}: {stderr}");
    }
}

#[test]
fn quiet_keeps_errors_only() {
    let output = run(&["prove", MATE1, "--guide", "hand", "-q"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let output = run(&["prove", "not a fen", "--guide", "hand", "-q"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr.starts_with("error: "), "{stderr}");
}

#[test]
fn info_prints_one_summary_and_debug_adds_lines() {
    let info = run(&["prove", MATE1, "--guide", "hand", "--json"]);
    assert_eq!(info.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&info.stderr);
    let lines: Vec<&str> = stderr.lines().collect();
    // A mate in one finishes before any tick: one summary, no progress.
    assert_eq!(lines.len(), 1, "{stderr}");
    // The elapsed field is one decimal and a loaded host can read 0.1 s for
    // this mate in one; the line's level and command are what F4 pins.
    assert!(lines[0].contains(" info prove: "), "{stderr}");
    assert!(lines[0].contains("win in"), "{stderr}");
    assert!(lines[0].contains(" child evals"), "{stderr}");

    let debug = run(&["prove", MATE1, "--guide", "hand", "--json", "-v"]);
    let stderr = String::from_utf8_lossy(&debug.stderr);
    assert!(stderr.contains("debug prove: searching "), "{stderr}");
    assert!(stderr.contains("info prove: win in "), "{stderr}");
    assert!(stderr.contains("debug prove: root "), "{stderr}");
}

#[test]
fn progress_is_on_stderr_and_json_stdout_is_one_line() {
    let output = run(&[
        "prove",
        START,
        "--guide",
        "hand",
        "--seconds",
        "2",
        "--json",
        "-v",
    ]);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.lines().count(), 1, "{stdout}");
    assert!(!stdout.contains(" nodes "), "{stdout}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("info prove: "), "{stderr}");
    assert!(stderr.contains(" nodes "), "{stderr}");
    assert!(stderr.contains("/s root "), "{stderr}");
    assert!(stderr.contains("table "), "{stderr}");
}

fn counters(output: &Output) -> serde_json::Value {
    let result = json_line(output);
    serde_json::json!({
        "found": result["found"],
        "mate": result["mate"],
        "nodes": result["nodes"],
        "child_evals": result["child_evals"],
        "expansions": result["expansions"],
        "root": result["root"],
    })
}

#[test]
fn logging_never_moves_the_search() {
    let levels: &[&[&str]] = &[&["-q"], &[], &["-v"]];
    // A capped search and a completed one, plus all three guard cells at a
    // fixed evaluation budget.
    let cases: &[(&str, &[&str])] = &[
        (CORE, &["--evals", "200000"]),
        (CORE, &["--seconds", "10"]),
        (EASY, &["--evals", "200000"]),
        (DEEP, &["--evals", "200000"]),
    ];
    for (fen, budget) in cases {
        let mut runs = Vec::new();
        for level in levels {
            let mut args = vec!["prove", fen, "--guide", "hand", "--threads", "1", "--json"];
            args.extend(budget.iter().copied());
            args.extend(level.iter().copied());
            let output = run(&args);
            assert_eq!(
                output.status.code(),
                Some(0),
                "{args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            runs.push(counters(&output));
        }
        assert_eq!(runs[0], runs[1], "{fen}: logging off moved the search");
        assert_eq!(runs[0], runs[2], "{fen}: debug moved the search");
    }
}
