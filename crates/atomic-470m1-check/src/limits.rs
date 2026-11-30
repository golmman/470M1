//! The checker's limits and the walk's deadline and position counters.
//!
//! Provenance: adapted from provari `src/check.rs`; split here by plan 7, no
//! code re-copied. See `PROVENANCE.md`.
use std::time::{Duration, Instant};

use crate::error::Rejection;

/// The stack of a checking thread, for proofs with long lines.
pub(crate) const STACK: usize = 64 << 20;
/// The most checking threads one command may start.
pub(crate) const MOST_WORKERS: usize = 1 << 10;

/// What a proof may ask of the checker: the file's size, the header's, the
/// moves a compact proof writes, and the attacker moves along a line.
pub(crate) const MOST_BYTES: u64 = 1 << 30;
pub(crate) const MOST_HEADER: usize = 4096;
pub(crate) const MOST_POSITIONS: u64 = 20_000_000;
pub(crate) const MOST_DEPTH: usize = 10_000;
/// The positions a check may walk, some 1 GB for every 3 million.
pub(crate) const MOST_PLACES: usize = 20_000_000;
/// The highest 50-move counter of a position that is not over: one at 100
/// must already be.
pub(crate) const LAST: u32 = 99;

/// What the command line limits a check to.
#[derive(Clone, Copy, Default)]
pub(crate) struct Limits {
    /// The seconds a proof's check may take.
    pub(crate) seconds: Option<f64>,
    /// Whether proofs in JSON lines are refused.
    pub(crate) compact_only: bool,
}

impl Limits {
    pub(crate) fn deadline(self) -> Option<Instant> {
        self.seconds
            .map(|seconds| Instant::now() + Duration::from_secs_f64(seconds))
    }
}

/// Stops a walk at its limits, looked at on its first position and every
/// 1,024th after.
pub(crate) fn within(
    visits: &mut u64,
    deadline: Option<Instant>,
    places: usize,
) -> Result<(), Rejection> {
    *visits += 1;
    if *visits % 1024 != 1 {
        return Ok(());
    }
    if deadline.is_some_and(|deadline| Instant::now() > deadline) {
        return Err(Rejection::unchecked(
            "cannot check: it takes longer than the time allowed",
        ));
    }
    if places > MOST_PLACES {
        return Err(Rejection::unchecked(format!(
            "cannot check: more than {MOST_PLACES} positions"
        )));
    }
    Ok(())
}
