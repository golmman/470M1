//! The search's progress seam: a plain snapshot at each wall tick, and the
//! observer that receives it. The search never formats text or writes.

use std::time::Duration;

/// One progress sample from a running search.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Progress {
    /// Wall time since the search was built.
    pub elapsed: Duration,
    pub nodes: u64,
    pub evals: u64,
    pub expansions: u64,
    /// The root's current proof and disproof numbers, once it has combined
    /// them; `disproof == 0` marks a refutation.
    pub root: Option<(u32, u32)>,
    /// The share of the transposition table's slots taken, 0 to 1.
    pub table_fill: f64,
    /// The share of the proof table's slots taken, 0 to 1.
    pub proofs_fill: f64,
    /// The proofs filled their memory, which stopped the search.
    pub proofs_full: bool,
    /// The pass `shorten` is running, when it is.
    pub iteration: Option<u32>,
}

/// Receives a search's progress samples. Called only from the search's wall
/// tick, and only when `active`.
pub trait Observer {
    fn progress(&mut self, progress: &Progress);

    /// Whether a sample is wanted at all; false skips building it.
    fn active(&self) -> bool {
        true
    }
}

/// The default observer: nothing is wanted and nothing happens.
#[derive(Clone, Copy, Debug, Default)]
pub struct Noop;

impl Observer for Noop {
    fn progress(&mut self, _progress: &Progress) {}

    fn active(&self) -> bool {
        false
    }
}

impl<T: Observer + ?Sized> Observer for &mut T {
    fn progress(&mut self, progress: &Progress) {
        (**self).progress(progress);
    }

    fn active(&self) -> bool {
        (**self).active()
    }
}

#[cfg(test)]
mod tests {
    use super::{Noop, Observer, Progress};
    use std::time::Duration;

    #[derive(Default)]
    struct Recorder {
        events: Vec<Progress>,
    }

    impl Observer for Recorder {
        fn progress(&mut self, progress: &Progress) {
            self.events.push(*progress);
        }

        fn active(&self) -> bool {
            true
        }
    }

    fn sample() -> Progress {
        Progress {
            elapsed: Duration::from_secs(2),
            nodes: 2048,
            evals: 4000,
            expansions: 512,
            root: Some((3, 8)),
            table_fill: 0.25,
            proofs_fill: 0.5,
            proofs_full: false,
            iteration: Some(2),
        }
    }

    /// Every observer honours the seam: a sample reaches `progress`, and
    /// `active` decides whether the search builds one.
    fn contract<O: Observer>(observer: &mut O) {
        let sample = sample();
        observer.progress(&sample);
        let _ = observer.active();
    }

    #[test]
    fn the_seam_contract_holds_for_noop_and_a_recorder() {
        let mut noop = Noop;
        contract(&mut noop);
        assert!(!noop.active());

        let mut recorder = Recorder::default();
        contract(&mut recorder);
        assert!(recorder.active());
        assert_eq!(recorder.events, vec![sample()]);
    }

    #[test]
    fn a_mutable_reference_forwards_both_calls() {
        let mut recorder = Recorder::default();
        let mut observer = &mut recorder;
        contract(&mut observer);
        assert!(observer.active());
        assert_eq!(recorder.events, vec![sample()]);
    }

    #[test]
    fn noop_keeps_no_sample() {
        let mut noop = Noop;
        for _ in 0..10 {
            noop.progress(&sample());
        }
        assert!(!noop.active());
    }
}
