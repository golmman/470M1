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
    // A mate in one finishes before any tick: the summary and the final
    // stop line, no running progress.
    assert_eq!(lines.len(), 2, "{stderr}");
    // The elapsed field is one decimal and a loaded host can read 0.1 s for
    // this mate in one; the line's level and command are what F4 pins.
    assert!(lines[0].contains(" info prove: "), "{stderr}");
    assert!(lines[0].contains("win in"), "{stderr}");
    assert!(lines[0].contains(" child evals"), "{stderr}");
    assert!(lines[1].contains(" info prove: "), "{stderr}");
    assert!(lines[1].contains(" stop win"), "{stderr}");
    assert!(lines[1].contains(" evals "), "{stderr}");
    assert!(lines[1].contains(" expansions "), "{stderr}");
    assert!(lines[1].contains(" db -"), "{stderr}");

    let debug = run(&["prove", MATE1, "--guide", "hand", "--json", "-v"]);
    let stderr = String::from_utf8_lossy(&debug.stderr);
    assert!(stderr.contains("debug prove: searching "), "{stderr}");
    assert!(stderr.contains("info prove: win in "), "{stderr}");
    assert!(stderr.contains("debug prove: root "), "{stderr}");
    assert!(
        stderr
            .lines()
            .last()
            .is_some_and(|line| line.contains(" stop win")),
        "{stderr}"
    );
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
    assert!(stderr.contains(" evals "), "{stderr}");
    assert!(stderr.contains(" expansions "), "{stderr}");
    assert!(stderr.contains(" db -"), "{stderr}");
    assert!(stderr.contains(" stop deadline"), "{stderr}");
}

#[test]
fn final_stop_line_covers_every_reason() {
    // win
    let win = run(&["prove", MATE1, "--guide", "hand", "--json"]);
    let stderr = String::from_utf8_lossy(&win.stderr);
    assert!(
        stderr.lines().last().unwrap().contains(" stop win"),
        "{stderr}"
    );

    // refuted
    let over = "4k3/8/8/8/8/8/4P3/4K3 w - - 100 80";
    let refuted = run(&["prove", over, "--guide", "hand", "--json"]);
    let stderr = String::from_utf8_lossy(&refuted.stderr);
    assert!(
        stderr.lines().last().unwrap().contains(" stop refuted"),
        "{stderr}"
    );
    let json = json_line(&refuted);
    assert_eq!(json["stop"], "refuted");
    assert_eq!(json["interrupted"], false);

    // evals
    let evals = run(&[
        "prove",
        CORE,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--evals",
        "1000",
        "--json",
    ]);
    let stderr = String::from_utf8_lossy(&evals.stderr);
    assert!(
        stderr.lines().last().unwrap().contains(" stop evals"),
        "{stderr}"
    );
    let json = json_line(&evals);
    assert_eq!(json["stop"], "evals");
    assert!(json["root"].is_array());
    assert!(json["table_fill"].as_f64().is_some());
    assert!(json["proofs_fill"].as_f64().is_some());
    assert!(json.get("iteration").is_some());

    // deadline
    let deadline = run(&[
        "prove",
        CORE,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--seconds",
        "0.2",
        "--json",
    ]);
    let stderr = String::from_utf8_lossy(&deadline.stderr);
    assert!(
        stderr.lines().last().unwrap().contains(" stop deadline"),
        "{stderr}"
    );
    assert_eq!(json_line(&deadline)["stop"], "deadline");

    // proofs full: a tiny proof share fills on the core search.
    let full = run(&[
        "prove",
        CORE,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--memory",
        "1",
        "--seconds",
        "1",
        "--json",
    ]);
    let json = json_line(&full);
    let stderr = String::from_utf8_lossy(&full.stderr);
    if json["stop"] == "proofs full" {
        assert_eq!(json["interrupted"], false);
        assert!(json["error"].as_str().unwrap().contains("proofs filled"));
        assert!(
            stderr.lines().last().unwrap().contains(" stop proofs full"),
            "{stderr}"
        );
    } else {
        // The tiny search may finish by deadline before the table fills.
        assert!(json["stop"].is_string(), "{json}");
    }

    // A database adds its live counters to the final line and the result.
    let dir = tmp("logging-db");
    fs::create_dir_all(&dir).unwrap();
    let db = format!("{dir}/logging.proofdb");
    let _ = fs::remove_file(&db);
    let with_db = run(&[
        "prove",
        MATE1,
        "--guide",
        "hand",
        "--threads",
        "1",
        "--db",
        &db,
        "--json",
    ]);
    assert_eq!(with_db.status.code(), Some(0));
    let json = json_line(&with_db);
    let stderr = String::from_utf8_lossy(&with_db.stderr);
    assert!(stderr.contains("db facts_added "), "{stderr}");
    assert!(stderr.contains(" entries "), "{stderr}");
    assert!(stderr.contains(" bytes "), "{stderr}");
    assert!(json["db"]["facts_added"].as_u64().unwrap() > 0);
    assert!(json["db"]["entries"].as_u64().unwrap() > 0);
    assert!(json["db"]["bytes"].as_u64().unwrap() > 0);
    assert_eq!(json["db"]["entries"], json["db"]["entries_added"]);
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

#[test]
fn progress_cadence_never_moves_the_search() {
    let mut runs = Vec::new();
    for cadence in ["1", "0.05", "10"] {
        let output = run(&[
            "prove",
            CORE,
            "--guide",
            "hand",
            "--threads",
            "1",
            "--evals",
            "200000",
            "--progress-seconds",
            cadence,
            "--json",
        ]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{cadence}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let json = json_line(&output);
        assert_eq!(json["config"]["progress_seconds"], {
            let value: f64 = cadence.parse().unwrap();
            serde_json::json!(value)
        });
        runs.push(counters(&output));
    }
    assert_eq!(runs[0], runs[1], "0.05 s cadence moved the search");
    assert_eq!(runs[0], runs[2], "10 s cadence moved the search");
}
