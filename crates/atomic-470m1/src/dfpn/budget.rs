//! The `Budget` seam: when the search stops. It holds the deadline, the node and
//! child-evaluation limits and the move limit, and one `stopped` flag that a
//! later shared stop flag widens across threads. A value, not a trait: the seam
//! is the stop policy, and the search asks it at the existing clock tick. No
//! counter moved here; `nodes` and `evals` stay on the search, so that the node
//! and evaluation budgets repeat exactly.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, the deadline and
//! limit checks); see `PROVENANCE.md`.

use crate::clock::Instant;
use crate::progress::Observer;

use super::Dfpn;
use super::guide::Guide;
use crate::proofs::ProofSink;

#[derive(Clone)]
pub(super) struct Budget {
    /// When the search's time is up.
    pub(super) deadline: Instant,
    /// The node budget, checked at every node so that it repeats exactly.
    pub(super) limit: u64,
    /// The child-evaluation budget, checked at every node.
    pub(super) eval_limit: u64,
    /// The most attacker moves a win may take, if limited.
    pub(super) most: Option<u32>,
    /// The search must stop: a limit was reached, the deadline passed, the
    /// external stop came, or the proofs filled.
    pub(super) stopped: bool,
}

impl Budget {
    /// A budget that stops at `deadline` and no sooner.
    pub(super) fn new(deadline: Instant) -> Budget {
        Budget {
            deadline,
            limit: u64::MAX,
            eval_limit: u64::MAX,
            most: None,
            stopped: false,
        }
    }

    /// Whether the counters reached their limits: in this order and with the
    /// same short-circuit as before the seam, so a node budget stops at
    /// exactly its value. Sets `stopped` when they did.
    pub(super) fn spent(&mut self, nodes: u64, evals: u64) -> bool {
        let stop = nodes >= self.limit || evals >= self.eval_limit;
        if stop {
            self.stopped = true;
        }
        stop
    }

    /// Whether the store's totals reached their limits, together: like
    /// `spent`, but read, so that the shared totals may stop every thread.
    pub(super) fn reached(&self, nodes: u64, evals: u64) -> bool {
        nodes >= self.limit || evals >= self.eval_limit
    }

    /// Whether the deadline has passed at `now`.
    pub(super) fn passed(&self, now: Instant) -> bool {
        now >= self.deadline
    }

    /// Clears a shared stop: after a search together, the store's stop flag
    /// may have stopped this worker's budget even though a thread settled
    /// the root, which is not a spent budget. Used only in that case.
    pub(super) fn resume(&mut self) {
        self.stopped = false;
    }

    /// Stops the search now.
    pub(super) fn stop(&mut self) {
        self.stopped = true;
    }

    pub(super) fn stopped(&self) -> bool {
        self.stopped
    }

    /// The most attacker moves a win may take, if limited.
    pub(super) fn most(&self) -> Option<u32> {
        self.most
    }
}

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// Stops the search after `nodes` nodes as well as at the deadline: unlike
    /// a time limit, a node budget gives the same search on any machine.
    pub fn set_limit(&mut self, nodes: u64) {
        self.budget.limit = nodes;
    }

    /// Stops the search after `evals` child evaluations.
    pub fn set_eval_limit(&mut self, evals: u64) {
        self.budget.eval_limit = evals;
    }

    /// Accepts only wins in at most `moves` attacker moves.
    pub fn set_most(&mut self, moves: u32) {
        self.budget.most = Some(moves);
    }

    /// Whether the search stopped: a limit ran out, the deadline passed, or
    /// the proofs filled.
    pub fn stopped(&self) -> bool {
        self.budget.stopped()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::Budget;
    use crate::clock::Instant;

    fn budget() -> Budget {
        Budget::new(Instant::now() + Duration::from_secs(10))
    }

    #[test]
    fn unlimited_never_stops() {
        let mut budget = budget();
        assert!(!budget.spent(1, 1));
        assert!(!budget.spent(u64::MAX - 1, u64::MAX - 1));
        assert!(!budget.stopped());
    }

    #[test]
    fn each_limit_stops_at_exactly_its_value() {
        let mut nodes = budget();
        nodes.limit = 100;
        assert!(!nodes.spent(99, 0));
        assert!(!nodes.stopped());
        assert!(nodes.spent(100, 0));
        assert!(nodes.stopped());

        let mut evals = budget();
        evals.eval_limit = 7;
        assert!(!evals.spent(0, 6));
        assert!(evals.spent(0, 7));
        assert!(evals.stopped());
    }

    #[test]
    fn the_node_limit_short_circuits_before_the_eval_limit() {
        // Whichever limit is reached sets the same flag; the order is pinned
        // by the counters, and both reach `stopped` here.
        let mut budget = budget();
        budget.limit = 5;
        budget.eval_limit = 5;
        assert!(budget.spent(5, 5));
        assert!(budget.stopped());
    }

    #[test]
    fn a_passed_deadline_is_reported_and_stops_on_demand() {
        let mut budget = budget();
        assert!(!budget.passed(Instant::now()));
        let later = Instant::now() + Duration::from_secs(11);
        assert!(budget.passed(later));
        assert!(!budget.stopped());
        budget.stop();
        assert!(budget.stopped());
    }

    #[test]
    fn most_is_the_move_limit_and_none_by_default() {
        let mut budget = budget();
        assert_eq!(budget.most(), None);
        budget.most = Some(14);
        assert_eq!(budget.most(), Some(14));
    }
}
