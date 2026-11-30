//! The `dfpn` module's contract tests: the pinned counters, the proof and
//! checker round trips, repetition and the 50-move limit, the progress seam, and
//! the guide, budget and deadline contracts.
//!
//! Moved here from `dfpn.rs` by plan 5; the guide, budget and move-limit tests
//! are new. Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, tests);
//! see `PROVENANCE.md`.
use std::time::{Duration, Instant};

use super::{Child, Dfpn, Hand, INFINITY, NoGuide, Numbers, Value, combine, share, widen};
use crate::board::Position;
use crate::progress::{Noop, Observer, Progress};

fn child_at(hash: u64, proof: u32, disproof: u32) -> Child {
    Child {
        m: Default::default(),
        hash,
        counter: 0,
        value: Value::open(Numbers { proof, disproof }),
        exploded: false,
        winning: false,
        score: 0,
        simulated: false,
        fresh: false,
        group: false,
    }
}

fn child(proof: u32, disproof: u32) -> Child {
    child_at(0, proof, disproof)
}

#[test]
fn values_and_thresholds() {
    let won = combine(&[child(0, INFINITY)], true, 0);
    assert_eq!((won.0.numbers.proof, won.0.numbers.disproof), (0, INFINITY));
    let lost = combine(&[child(INFINITY, 0)], true, 0);
    assert_eq!(
        (lost.0.numbers.proof, lost.0.numbers.disproof),
        (INFINITY, 0)
    );
    let open = combine(&[child(3, 5), child(7, 2)], true, 0);
    assert_eq!((open.0.numbers.proof, open.0.numbers.disproof), (3, 7));
    assert_eq!(widen(8), 10);
    assert_eq!(widen(INFINITY), INFINITY);
    assert_eq!(share(INFINITY, 5, 2), INFINITY);
    assert_eq!(share(20, 5, 2), 17);
}

#[test]
fn a_seed_breaks_only_exact_ties() {
    let children = [child_at(1, 3, 5), child_at(2, 3, 5)];
    let (_, first, _) = combine(&children, true, 0);
    assert_eq!(first, 0, "seed 0 keeps the first child");
    let mut reordered = false;
    for seed in 1..=20u64 {
        let (_, best, _) = combine(&children, true, seed.wrapping_mul(0xD1B5_4A32_D192_ED03));
        reordered |= best == 1;
    }
    assert!(
        reordered,
        "a seed can reorder children with equal numbers and history"
    );
}

fn core_counters(
    seed: u64,
    limit: Option<u64>,
) -> (Option<u32>, u64, u64, u64, Option<(u32, u32)>) {
    let root =
        crate::position("r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1")
            .unwrap();
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 16),
        Noop,
    )
    .expect("the test's memory");
    search.set_seed(seed);
    if let Some(limit) = limit {
        search.set_limit(limit);
    }
    let moves = search.solve(&root);
    (
        moves,
        search.nodes,
        search.evals,
        search.expansions,
        search.root_numbers,
    )
}

#[test]
fn seed_zero_keeps_the_core_tree_unchanged() {
    // One deterministic node budget, pinned so that a guide or tie-break
    // change cannot slip through unnoticed.
    assert_eq!(
        core_counters(0, Some(100_000)),
        (None, 100_005, 1_181_957, 58_248, Some((371, 26_198)))
    );
}

#[test]
fn seeds_are_deterministic() {
    for seed in 1..=2 {
        assert_eq!(
            core_counters(seed, Some(100_000)),
            core_counters(seed, Some(100_000))
        );
    }
}

#[test]
fn a_seed_does_not_change_a_proof() {
    let root =
        crate::position("r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1")
            .unwrap();
    for seed in 1..=2 {
        let mut search = Dfpn::try_new(
            &root,
            Hand,
            Instant::now() + Duration::from_secs(10),
            (16, 16),
            Noop,
        )
        .expect("the test's memory");
        search.set_seed(seed);
        let moves = search.solve(&root);
        assert!(moves.is_some(), "seed {seed}: no win");
        let (_, bytes) = crate::format::encode(&root, root.turn(), |pos| {
            let key = (pos.hash(), pos.halfmoves());
            search.winning_move(pos, &key)
        })
        .unwrap();
        let checked = atomic_470m1_check::check_proof("core", &bytes);
        assert_eq!(checked["valid"], true, "seed {seed}: {checked}");
    }
}

#[test]
fn a_repeated_position_is_a_draw() {
    let root = crate::position("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").unwrap();
    let mut search = Dfpn::try_new(
        &root,
        NoGuide,
        Instant::now() + Duration::from_secs(1),
        (1, 1),
        Noop,
    )
    .expect("the test's memory");
    let hash = root.hash();
    let bit = (hash >> 54) as usize;
    search.repetitions[bit >> 6] |= 1 << (bit & 63);
    search.path.push(hash);
    assert_eq!(search.repeated(hash, 2), Some(0));
}

#[test]
fn the_fifty_move_limit_is_not_a_win() {
    let root = crate::position("4k3/8/8/8/8/8/4P3/4K3 w - - 100 80").unwrap();
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(1),
        (1, 1),
        Noop,
    )
    .expect("the test's memory");
    assert_eq!(search.solve(&root), None);
}

#[test]
fn proves_core_and_writes_a_checked_proof() {
    let root =
        crate::position("r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1")
            .unwrap();
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 16),
        Noop,
    )
    .expect("the test's memory");
    assert_eq!(search.solve(&root), Some(14));
    let (header, bytes) = crate::format::encode(&root, root.turn(), |pos| {
        let key = (pos.hash(), pos.halfmoves());
        search.winning_move(pos, &key)
    })
    .unwrap();
    assert_eq!(header.moves, 14);
    let checked = atomic_470m1_check::check_proof("core", &bytes);
    assert_eq!(checked["valid"], true, "{checked}");
}

#[derive(Default)]
struct Recorder {
    events: Vec<Progress>,
}

impl Observer for Recorder {
    fn progress(&mut self, progress: &Progress) {
        self.events.push(*progress);
    }
}

fn core_root() -> Position {
    crate::position("r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1").unwrap()
}

#[test]
fn a_running_search_samples_progress() {
    let root = core_root();
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 16),
        Recorder::default(),
    )
    .expect("the test's memory");
    // The first wall tick is due now.
    search.next_progress = search.started;
    search.set_limit(5_000);
    search.solve(&root);
    assert!(search.nodes > 1024);
    assert!(!search.observer.events.is_empty());
    assert!(search.observer.events[0].nodes >= 1024);
}

#[test]
fn a_second_progress_tick_waits_a_second() {
    let root = core_root();
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 16),
        Recorder::default(),
    )
    .expect("the test's memory");
    search.next_progress = search.started;
    search.nodes = 1023;
    search.tick();
    assert_eq!(search.observer.events.len(), 1);
    search.nodes = 2047;
    search.tick();
    assert_eq!(search.observer.events.len(), 1);
}

#[test]
fn noop_asks_for_no_sample() {
    let root = core_root();
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 16),
        Noop,
    )
    .expect("the test's memory");
    search.next_progress = search.started;
    search.nodes = 1023;
    search.tick();
    assert!(!search.observer.active());
}

#[test]
fn solve_resets_the_live_root() {
    let root = crate::position("4k3/8/8/8/8/8/4P3/4K3 w - - 100 80").unwrap();
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(1),
        (1, 1),
        Noop,
    )
    .expect("the test's memory");
    search.live_root = Some((7, 9));
    assert_eq!(search.solve(&root), None);
    assert_eq!(search.live_root, None);
}

#[test]
fn a_known_loss_is_not_proved() {
    let root =
        crate::position("rnbqkbnr/ppp1pQ1p/3p1pp1/8/8/4P3/PPPP1PPP/RNB1KBNR b KQkq - 1 4").unwrap();
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(2),
        (16, 16),
        Noop,
    )
    .expect("the test's memory");
    assert_eq!(search.solve(&root), None);
}

#[test]
fn a_passed_deadline_stops_at_the_wall_tick() {
    let root = core_root();
    let mut search =
        Dfpn::try_new(&root, Hand, Instant::now(), (16, 16), Noop).expect("the test's memory");
    assert_eq!(search.solve(&root), None);
    assert!(search.stopped(), "the passed deadline stops the search");
    assert!(search.nodes >= 1024, "no wall tick had run yet");
}

#[test]
fn the_move_limit_still_bounds_a_win() {
    // A mate in one: a limit of one attacker move finds it, a limit of none
    // does not.
    let root = crate::position("6rk/8/8/8/8/8/8/6QK w - - 0 1").unwrap();
    let solve = |most: u32| {
        let mut search = Dfpn::try_new(
            &root,
            Hand,
            Instant::now() + Duration::from_secs(2),
            (1, 1),
            Noop,
        )
        .expect("the test's memory");
        search.set_most(most);
        search.solve(&root)
    };
    assert_eq!(solve(1), Some(1));
    assert_eq!(solve(0), None);
}
