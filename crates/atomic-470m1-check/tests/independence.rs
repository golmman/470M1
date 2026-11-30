//! The checker stays independent: its source names no prover crate and its
//! manifest lists only the checker's three dependencies.

use std::fs;
use std::path::{Path, PathBuf};

/// The checker's source uses `crate::` and `super::` freely, but never the
/// prover's crates.
#[test]
fn the_checker_does_not_import_the_prover() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    walk_sources(&root, &mut files);
    assert!(!files.is_empty());
    for path in files {
        let source = fs::read_to_string(&path).expect("source");
        for name in ["atomic_470m1", "atomic_movegen"] {
            assert!(
                !source.contains(name),
                "{}: the checker names {name}",
                path.display()
            );
        }
    }
}

/// The checker's dependencies are exactly shakmaty, serde_json and zstd, with
/// no dev-dependency through which the prover could reach back in.
#[test]
fn the_checker_manifest_lists_only_its_allowed_dependencies() {
    let manifest = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("manifest");
    let mut section = String::new();
    let mut dependencies = Vec::new();
    let mut others = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|line| line.strip_suffix(']'))
        {
            section = name.to_owned();
            if section != "dependencies" && section.ends_with("dependencies") {
                others.push(section.clone());
            }
            continue;
        }
        let Some(name) = line.split('=').next().map(str::trim) else {
            continue;
        };
        if name.is_empty() || name.starts_with('#') || section != "dependencies" {
            continue;
        }
        dependencies.push(name.to_owned());
    }
    dependencies.sort();
    assert_eq!(dependencies, ["serde_json", "shakmaty", "zstd"]);
    assert!(
        others.is_empty(),
        "unexpected dependency sections: {others:?}"
    );
}

fn walk_sources(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("source directory") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            walk_sources(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}
