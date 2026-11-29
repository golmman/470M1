//! The checker's entry: options, paths, one proof, and its verdict line.
//!
//! Provenance: adapted from provari `src/check.rs`; split here by plan 7, no
//! code re-copied. See `PROVENANCE.md`.
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use crate::compact::{check_compact, compact_header};
use crate::error::{Error, Rejection};
use crate::jsonl::check;
use crate::limits::{Limits, MOST_BYTES, MOST_WORKERS, STACK};

/// What the caller limits a check to.
#[derive(Clone, Copy, Debug)]
pub struct CheckOptions {
    /// How many checks run at a time, `1..=MOST_WORKERS`.
    pub workers: usize,
    /// The seconds a proof's check may take, finite and positive.
    pub seconds: Option<f64>,
    /// Whether proofs in JSON lines are refused.
    pub compact_only: bool,
}

/// Checks every path's proof and returns its verdict line, in input order.
/// Out-of-range options are an error here too, so the entry never panics.
pub fn check_paths(proofs: &[PathBuf], options: CheckOptions) -> Result<Vec<Value>, Error> {
    if !(1..=MOST_WORKERS).contains(&options.workers) {
        return Err(Error::Options(format!(
            "workers is 1..={MOST_WORKERS}, not {}",
            options.workers
        )));
    }
    if let Some(seconds) = options.seconds {
        if !seconds.is_finite() || seconds <= 0.0 {
            return Err(Error::Options(format!(
                "seconds must be finite and positive, not {seconds}"
            )));
        }
        if Duration::try_from_secs_f64(seconds).is_err() {
            return Err(Error::Options(format!("seconds is too large: {seconds}")));
        }
    }
    if proofs.is_empty() {
        return Err(Error::Options("no proofs given".to_owned()));
    }
    let limits = Limits {
        seconds: options.seconds,
        compact_only: options.compact_only,
    };
    let workers = options.workers;
    let next = AtomicUsize::new(0);
    let results = Mutex::new((0..proofs.len()).map(|_| None).collect::<Vec<_>>());
    std::thread::scope(|scope| -> Result<(), Error> {
        let mut started = Vec::with_capacity(workers);
        for _ in 0..workers {
            let handle = std::thread::Builder::new()
                .stack_size(STACK)
                .spawn_scoped(scope, || {
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(path) = proofs.get(index) else {
                            break;
                        };
                        let result = check_file(path, limits);
                        let Ok(mut slots) = results.lock() else {
                            return;
                        };
                        slots[index] = Some(result);
                    }
                })
                .map_err(|error| {
                    Error::Thread(format!("cannot start a checking thread: {error}"))
                })?;
            started.push(handle);
        }
        for handle in started {
            handle
                .join()
                .map_err(|_| Error::Thread("a checking thread stopped unexpectedly".to_owned()))?;
        }
        Ok(())
    })?;
    let results = results
        .into_inner()
        .map_err(|_| Error::Thread("a checking thread stopped unexpectedly".to_owned()))?;
    let mut lines = Vec::with_capacity(proofs.len());
    for (path, result) in proofs.iter().zip(results) {
        let result = result.ok_or(Error::Incomplete)?;
        lines.push(verdict(&path.display().to_string(), result));
    }
    Ok(lines)
}

/// Checks one proof from its bytes, as `check_paths` checks a file, without its
/// limits on time: the JSON line it would print, named `name`. The browser
/// build's entry point.
pub fn check_proof(name: &str, bytes: &[u8]) -> Value {
    verdict(name, check_bytes(bytes, Limits::default()))
}

/// What a valid proof shows: the attacker positions it proves, its length,
/// and the 50-move counter up to which its root may go.
pub(crate) type Shown = (usize, Value, u32);

/// A proof's JSON line: `valid` true with what it proves, or false with
/// why, or null where it could not be checked.
fn verdict(name: &str, result: Result<Shown, Rejection>) -> Value {
    match result {
        Ok((won, moves, counter)) => json!({
            "proof": name,
            "valid": true,
            "won_positions": won,
            "moves": moves,
            "highest_counter": counter,
        }),
        Err(Rejection::Unchecked(error)) => json!({
            "proof": name,
            "valid": Value::Null,
            "error": error,
        }),
        Err(Rejection::Invalid(error)) => json!({
            "proof": name,
            "valid": false,
            "error": error,
        }),
    }
}

pub(crate) fn check_file(path: &Path, limits: Limits) -> Result<Shown, Rejection> {
    let size = fs::metadata(path)
        .map_err(|error| Rejection::invalid(format!("cannot read: {error}")))?
        .len();
    if size > MOST_BYTES {
        return Err(Rejection::unchecked(format!(
            "cannot check: larger than {MOST_BYTES} bytes"
        )));
    }
    let bytes =
        fs::read(path).map_err(|error| Rejection::invalid(format!("cannot read: {error}")))?;
    check_bytes(&bytes, limits)
}

/// Checks a proof in either format.
pub(crate) fn check_bytes(bytes: &[u8], limits: Limits) -> Result<Shown, Rejection> {
    let deadline = limits.deadline();
    if let Some((header, body)) = compact_header(bytes) {
        return check_compact(&header, body, deadline);
    }
    if limits.compact_only {
        return Err(Rejection::invalid("not in the compact format"));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| Rejection::invalid("neither format"))?;
    check(text, deadline)
}
