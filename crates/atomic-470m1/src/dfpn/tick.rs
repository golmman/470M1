//! The search's clock tick: the 1024-node wall branch that checks the deadline
//! and samples progress for the observer.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, the progress tick);
//! see `PROVENANCE.md`.

use std::time::Duration;

use super::*;

/// How often a running search samples its progress, at the wall tick.
pub(super) const PROGRESS_EVERY: Duration = Duration::from_secs(1);
/// The clusters one progress sample reads; an integer percentage needs no
/// more, and the filter's own estimate keeps the full sample.
const PROGRESS_TABLE_CLUSTERS: usize = 4096;

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    pub(super) fn tick(&mut self) {
        self.nodes += 1;
        let sink_stop = self.sink.stopped();
        if sink_stop {
            self.budget.stop();
            if self.together {
                self.store.stop.store(true, Relaxed);
            }
        }
        if self.together {
            return self.tick_together();
        }
        let stop = sink_stop || self.budget.spent(self.nodes, self.evals);
        if !stop && self.nodes.is_multiple_of(1024) {
            let now = Instant::now();
            self.guide.wall_tick(now.duration_since(self.started));
            if self.budget.passed(now) {
                self.budget.stop();
            } else if self.external_stop_requested() {
                self.budget.stop();
                self.interrupted = true;
            } else {
                if now >= self.next_progress {
                    self.next_progress = now + self.progress_every;
                    if self.observer.active() {
                        let progress = self.progress(now, self.nodes, self.evals, self.expansions);
                        self.observer.progress(&progress);
                    }
                }
                if let Some(_) = self.checkpoint_every
                    && !self.budget.stopped()
                    && now >= self.next_checkpoint
                {
                    self.paused = true;
                }
            }
        }
    }

    /// The search's current snapshot, for the final stop line.
    pub fn snapshot(&self) -> Progress {
        let now = Instant::now();
        self.progress(now, self.nodes, self.evals, self.expansions)
    }

    /// The snapshot a wall tick hands the observer: the store's totals when
    /// the threads search together, this worker's own when alone.
    pub(super) fn progress(
        &self,
        now: Instant,
        nodes: u64,
        evals: u64,
        expansions: u64,
    ) -> Progress {
        Progress {
            elapsed: now.duration_since(self.started),
            nodes,
            evals,
            expansions,
            root: self.live_root,
            table_fill: self.table().fill_sample(PROGRESS_TABLE_CLUSTERS),
            proofs_fill: self.proofs().fill(),
            proofs_full: self.full,
            iteration: self.iteration,
        }
    }
}
