//! `--guide model`: its data digests, typed load errors and 1-thread
//! determinism. The network is a local input, so a checkout without `data/`
//! skips the search tests; a wrong network is always a typed error.

use std::fs;
use std::process::{Command, Output};

const CORE: &str = "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1";
const NETWORK_SHA256: &str = "3d76258c556ce216d088f89ff094dadab4310e3838110c64f66049b6ab5c40b1";
const MODEL_SHA256: &str = "51be8f472304ce535a385ad88906c75a976e5c8d2b267162bd9818a59231882b";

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

fn data_ready() -> bool {
    cfg!(feature = "bundled-data")
        || (std::path::Path::new("data/model.json").is_file()
            && std::path::Path::new("data/network.nnue").is_file())
}

#[test]
fn model_runs_are_deterministic_at_one_thread() {
    if !data_ready() {
        return;
    }
    let mut runs = Vec::new();
    for _ in 0..3 {
        let output = run(&[
            "prove",
            CORE,
            "--guide",
            "model",
            "--threads",
            "1",
            "--evals",
            "20000",
            "--json",
        ]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        runs.push(json_line(&output));
    }
    for field in [
        "found",
        "mate",
        "nodes",
        "child_evals",
        "expansions",
        "root",
    ] {
        assert_eq!(runs[0][field], runs[1][field], "{field}: repeat 2 moved");
        assert_eq!(runs[0][field], runs[2][field], "{field}: repeat 3 moved");
    }
    assert_eq!(runs[0]["guide"], "model");
    assert_eq!(runs[0]["grade"], false);
    assert!(runs[0].get("model_sha256").is_none());
    assert!(runs[0].get("network_sha256").is_none());
}

#[test]
fn data_digests_are_opt_in_and_move_nothing() {
    if !data_ready() {
        return;
    }
    let plain = json_line(&run(&[
        "prove",
        CORE,
        "--guide",
        "model",
        "--threads",
        "1",
        "--evals",
        "20000",
        "--json",
    ]));
    assert!(plain.get("model_sha256").is_none());
    assert!(plain.get("network_sha256").is_none());

    let digested = json_line(&run(&[
        "prove",
        CORE,
        "--guide",
        "model",
        "--threads",
        "1",
        "--evals",
        "20000",
        "--json",
        "--data-digest",
    ]));
    assert_eq!(digested["model_sha256"], MODEL_SHA256);
    assert_eq!(digested["network_sha256"], NETWORK_SHA256);
    for field in [
        "found",
        "mate",
        "nodes",
        "child_evals",
        "expansions",
        "root",
    ] {
        assert_eq!(
            plain[field], digested[field],
            "{field} moved with the digest"
        );
    }
}

#[test]
fn data_digest_without_json_is_a_usage_error() {
    let output = run(&["prove", CORE, "--guide", "model", "--data-digest"]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("--json"), "{stderr}");
}

#[test]
fn grade_turns_the_model_grading_on_in_json() {
    if !data_ready() {
        return;
    }
    let output = run(&[
        "prove",
        CORE,
        "--guide",
        "model",
        "--grade",
        "--threads",
        "1",
        "--evals",
        "20000",
        "--json",
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result = json_line(&output);
    assert_eq!(result["grade"], true);
    assert_eq!(result["guide"], "model");
    assert!(result["nodes"].as_u64().unwrap_or(0) > 0);
}

#[test]
fn a_wrong_network_is_a_typed_error() {
    if !data_ready() {
        return;
    }
    let path = tmp("model-guide-wrong.nnue");
    fs::write(&path, [0u8; 12]).unwrap();
    let output = run(&[
        "prove",
        CORE,
        "--guide",
        "model",
        "--network",
        &path,
        "--evals",
        "10",
    ]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("the network"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
}

#[test]
fn hand_never_reads_the_model_paths() {
    let output = run(&[
        "prove",
        CORE,
        "--guide",
        "hand",
        "--model",
        "/nonexistent/model.json",
        "--network",
        "/nonexistent/network.nnue",
        "--evals",
        "1000",
        "--json",
        "--data-digest",
    ]);
    assert_eq!(output.status.code(), Some(0));
    let result = json_line(&output);
    assert_eq!(result["guide"], "hand");
    assert!(result.get("model_sha256").is_none());
    assert!(result.get("network_sha256").is_none());
}

/// The default guide is the learned one (`G11`): with no `--guide`, the run
/// is the explicit `--guide model` run on counters, mate and `.pvr` bytes.
#[test]
fn default_guide_is_the_model_and_matches_it() {
    if !data_ready() {
        return;
    }
    const MATE1: &str = "6rk/8/8/8/8/8/8/6QK w - - 0 1";
    let mut runs = Vec::new();
    for (name, guide) in [("default", None), ("explicit", Some("model"))] {
        let proof = tmp(&format!("model-guide-{name}.pvr"));
        let mut args = vec![
            "prove",
            MATE1,
            "--threads",
            "1",
            "--evals",
            "20000",
            "--json",
            "--proofs",
            &proof,
        ];
        if let Some(guide) = guide {
            args.extend(["--guide", guide]);
        }
        let output = run(&args);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result = json_line(&output);
        assert_eq!(result["config"]["guide"], "model", "{name}");
        runs.push((result, fs::read(&proof).unwrap()));
    }
    for field in [
        "found",
        "mate",
        "nodes",
        "child_evals",
        "expansions",
        "root",
    ] {
        assert_eq!(runs[0].0[field], runs[1].0[field], "{field} moved");
    }
    assert_eq!(runs[0].1, runs[1].1, "the .pvr bytes moved");
}

/// `bundled-data` carries the pinned files: with no path named and a working
/// directory without `data/`, the model still loads, the digests are the
/// pinned ones, and every counter matches the file-mode run.
#[cfg(feature = "bundled-data")]
#[test]
fn bundled_data_needs_no_files_and_moves_nothing() {
    let dir = tmp("model-guide-bundled-cwd");
    fs::create_dir_all(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_470MI"))
        .current_dir(&dir)
        .args([
            "prove",
            CORE,
            "--guide",
            "model",
            "--threads",
            "1",
            "--evals",
            "20000",
            "--json",
            "--data-digest",
        ])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let bundled = json_line(&output);
    assert_eq!(bundled["model_sha256"], MODEL_SHA256);
    assert_eq!(bundled["network_sha256"], NETWORK_SHA256);

    let file = json_line(&run(&[
        "prove",
        CORE,
        "--guide",
        "model",
        "--threads",
        "1",
        "--evals",
        "20000",
        "--json",
        "--data-digest",
    ]));
    for field in [
        "found",
        "mate",
        "nodes",
        "child_evals",
        "expansions",
        "root",
    ] {
        assert_eq!(
            file[field], bundled[field],
            "{field} moved with the feature"
        );
    }
}

/// The default is the learned guide and the bundled bytes are its data: a
/// bare `prove` in a directory without `data/` succeeds with the pinned
/// digests.
#[cfg(feature = "bundled-data")]
#[test]
fn the_bundled_default_needs_no_data() {
    let dir = tmp("model-guide-bundled-default-cwd");
    fs::create_dir_all(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_470MI"))
        .current_dir(&dir)
        .args(["prove", CORE, "--evals", "20000", "--json", "--data-digest"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result = json_line(&output);
    assert_eq!(result["guide"], "model");
    assert_eq!(result["model_sha256"], MODEL_SHA256);
    assert_eq!(result["network_sha256"], NETWORK_SHA256);
}

/// Without the feature, a directory without `data/` is a typed error for the
/// model guide and no obstacle for the hand guide. The default is the model
/// guide, so a bare `prove` must fail with a message naming `data/fetch.sh`,
/// never fall back to hand.
#[cfg(not(feature = "bundled-data"))]
#[test]
fn a_file_build_without_data_fails_only_the_model_guide() {
    let dir = tmp("model-guide-no-data-cwd");
    fs::create_dir_all(&dir).unwrap();
    let default = Command::new(env!("CARGO_BIN_EXE_470MI"))
        .current_dir(&dir)
        .args(["prove", CORE, "--evals", "10"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&default.stderr);
    assert_eq!(default.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("data/fetch.sh"), "{stderr}");
    assert!(stderr.contains("model.json"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");

    let model = Command::new(env!("CARGO_BIN_EXE_470MI"))
        .current_dir(&dir)
        .args(["prove", CORE, "--guide", "model", "--evals", "10"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&model.stderr);
    assert_eq!(model.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("model.json"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");

    let hand = Command::new(env!("CARGO_BIN_EXE_470MI"))
        .current_dir(&dir)
        .args(["prove", CORE, "--guide", "hand", "--evals", "10", "--json"])
        .output()
        .unwrap();
    assert_eq!(
        hand.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&hand.stderr)
    );
}
