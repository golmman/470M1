//! The writer's commit batching state: a commit is due at `records` or
//! `wait` after the first pending entry. Time is passed in, so tests inject
//! it.

use std::time::{Duration, Instant};

use super::coordinator::{BATCH_RECORDS, BATCH_WAIT};

/// The writer commit policy: records per frame and wait after the first.
pub(super) struct Policy {
    pub(super) records: usize,
    pub(super) wait: Duration,
}

impl Default for Policy {
    fn default() -> Policy {
        Policy {
            records: BATCH_RECORDS,
            wait: BATCH_WAIT,
        }
    }
}

/// Batches accepted facts: a commit is due at `records` or `wait` after the
/// first pending entry. Time is passed in, so tests inject it.
pub(super) struct Batch {
    records: usize,
    wait: Duration,
    since: usize,
    first: Option<Instant>,
}

impl Batch {
    pub(super) fn new(records: usize, wait: Duration) -> Batch {
        Batch {
            records,
            wait,
            since: 0,
            first: None,
        }
    }

    pub(super) fn note(&mut self, now: Instant) {
        if self.since == 0 {
            self.first = Some(now);
        }
        self.since += 1;
    }

    pub(super) fn due(&self, now: Instant) -> bool {
        self.since > 0
            && (self.since >= self.records
                || self
                    .first
                    .is_some_and(|first| now.duration_since(first) >= self.wait))
    }

    pub(super) fn timeout(&self, now: Instant) -> Option<Duration> {
        let first = self.first?;
        Some((first + self.wait).saturating_duration_since(now))
    }

    pub(super) fn reset(&mut self) {
        self.since = 0;
        self.first = None;
    }

    pub(super) fn pending(&self) -> bool {
        self.since > 0
    }
}
