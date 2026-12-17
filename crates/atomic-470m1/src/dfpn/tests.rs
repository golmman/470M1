//! The `dfpn` module's contract tests: the pinned counters, the proof and
//! checker round trips, repetition and the 50-move limit, the progress seam, and
//! the guide, budget and deadline contracts.
//!
//! Moved here from `dfpn.rs` by plan 5; the guide, budget and move-limit tests
//! are new. Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, tests);
//! see `PROVENANCE.md`.
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

use super::{Child, Dfpn, Hand, INFINITY, NoGuide, Numbers, Value, combine, share, widen};
use crate::board::Position;
use crate::progress::{Noop, Observer, Progress};
use crate::proofs::{Proof, ProofSink};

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
    let won = combine(&[child(0, INFINITY)], true, 0, |_, d| d);
    assert_eq!((won.0.numbers.proof, won.0.numbers.disproof), (0, INFINITY));
    let lost = combine(&[child(INFINITY, 0)], true, 0, |_, d| d);
    assert_eq!(
        (lost.0.numbers.proof, lost.0.numbers.disproof),
        (INFINITY, 0)
    );
    let open = combine(&[child(3, 5), child(7, 2)], true, 0, |_, d| d);
    assert_eq!((open.0.numbers.proof, open.0.numbers.disproof), (3, 7));
    assert_eq!(widen(8), 10);
    assert_eq!(widen(INFINITY), INFINITY);
    assert_eq!(share(INFINITY, 5, 2), INFINITY);
    assert_eq!(share(20, 5, 2), 17);
}

#[test]
fn a_seed_breaks_only_exact_ties() {
    let children = [child_at(1, 3, 5), child_at(2, 3, 5)];
    let (_, first, _) = combine(&children, true, 0, |_, d| d);
    assert_eq!(first, 0, "seed 0 keeps the first child");
    let mut reordered = false;
    for seed in 1..=20u64 {
        let (_, best, _) = combine(
            &children,
            true,
            seed.wrapping_mul(0xD1B5_4A32_D192_ED03),
            |_, d| d,
        );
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
        (None, 100_008, 1_172_228, 55_607, Some((383, 30_173)))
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

// Threads searching together (Stage B).

const MATE1: &str = "6rk/8/8/8/8/8/8/6QK w - - 0 1";

fn core_thread_counters(
    threads: usize,
    limit: Option<u64>,
) -> (Option<u32>, u64, u64, u64, Option<(u32, u32)>) {
    let root = core_root();
    let mut search = Dfpn::try_with_threads(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 16),
        Noop,
        threads,
    )
    .expect("the test's memory");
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
fn one_thread_repeats_exactly() {
    // The hard rule: `try_with_threads(1)` is `try_new`, counters and all.
    assert_eq!(
        core_thread_counters(1, Some(100_000)),
        (None, 100_008, 1_172_228, 55_607, Some((383, 30_173)))
    );
}

#[test]
fn threads_prove_the_same_wins() {
    for threads in [2, 4] {
        // Threads share the store, not the tree: they may find a win of
        // another length; what they must keep is finding one that checks.
        for fen in [
            MATE1,
            "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
        ] {
            let root = crate::position(fen).unwrap();
            let mut search = Dfpn::try_with_threads(
                &root,
                Hand,
                Instant::now() + Duration::from_secs(10),
                (16, 16),
                Noop,
                threads,
            )
            .expect("the test's memory");
            let moves = search.solve(&root);
            assert!(moves.is_some(), "{threads} threads, {fen}");
            let (_, bytes) = crate::format::encode(&root, root.turn(), |pos| {
                let key = (pos.hash(), pos.halfmoves());
                search.winning_move(pos, &key)
            })
            .unwrap();
            let checked = atomic_470m1_check::check_proof("threaded", &bytes);
            assert_eq!(checked["valid"], true, "{threads} threads: {checked}");
            assert!(
                search.store.busy.iter().all(|mark| mark.load(Relaxed) == 0),
                "{threads} threads: a busy mark outlived the search"
            );
        }
    }
}

#[test]
fn threads_stop_together_at_an_eval_budget() {
    let root = core_root();
    let limit = 50_000;
    let threads = 4;
    let mut search = Dfpn::try_with_threads(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 16),
        Noop,
        threads,
    )
    .expect("the test's memory");
    search.set_eval_limit(limit);
    assert_eq!(search.solve(&root), None);
    assert!(search.stopped());
    // A thread flushes at most every 1,024 of its nodes (plus a replay's),
    // each evaluating at most a full move list of children.
    let bound = limit + threads as u64 * (1024 + 16) * 128;
    assert!(
        search.evals >= limit && search.evals < bound,
        "evals {} not in [{limit}, {bound})",
        search.evals
    );
    assert!(
        search.store.busy.iter().all(|mark| mark.load(Relaxed) == 0),
        "a busy mark outlived the search"
    );
}

#[test]
fn full_proofs_stop_every_thread() {
    // Tiny proofs fill at once: `drop_mates` cannot save them and the full
    // store stops every thread rather than hanging.
    let root = core_root();
    let mut search = Dfpn::try_with_threads(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 1),
        Noop,
        4,
    )
    .expect("the test's memory");
    search.set_limit(2_000_000);
    let before = Instant::now();
    search.solve(&root);
    assert!(
        before.elapsed() < Duration::from_secs(30),
        "the threads did not stop together"
    );
    assert!(search.store.busy.iter().all(|mark| mark.load(Relaxed) == 0));
}

#[test]
fn a_dense_filter_is_dropped_together() {
    let root = core_root();
    let search = Dfpn::try_with_threads(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 16),
        Noop,
        4,
    )
    .expect("the test's memory");
    // Fill the shared filter past a quarter: `dense` then drops it alone.
    assert!(search.table().filtering());
    for hash in 0..(search.table().filter_bits() * 2) as u64 {
        search
            .table()
            .note(hash.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    }
    assert!(search.table().filter_is_dense());
    search.change_filter_alone();
    assert!(!search.table().filtering());
}

#[test]
fn each_thread_has_its_own_seed() {
    let root = core_root();
    let mut search = Dfpn::try_with_threads(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 16),
        Noop,
        4,
    )
    .expect("the test's memory");
    search.set_seed(7);
    let seeds: Vec<u64> = (1..4).map(|k| search.helper(k).seed).collect();
    for (k, seed) in seeds.iter().enumerate() {
        assert_eq!(
            *seed,
            search
                .seed
                .wrapping_add(0xD1B5_4A32_D192_ED03u64.wrapping_mul(k as u64 + 1))
        );
    }
    assert!(seeds.iter().all(|&seed| seed != search.seed));
    assert!(seeds.windows(2).all(|pair| pair[0] != pair[1]));
}

/// A sink that records accepted proofs; a clone is a fresh sink.
#[derive(Clone, Default)]
struct Capture(std::sync::Arc<std::sync::Mutex<Vec<(u64, Proof)>>>);

impl Capture {
    fn facts(&self) -> Vec<(u64, Proof)> {
        self.0.lock().unwrap().clone()
    }
}

impl ProofSink for Capture {
    fn accept(&self, hash: u64, proof: Proof) {
        self.0.lock().unwrap().push((hash, proof));
    }
}

/// A warm source over a fixed map; no accept.
#[derive(Clone, Default)]
struct Warm(std::sync::Arc<std::collections::HashMap<u64, Proof>>);

impl ProofSink for Warm {
    fn warm(&self, hash: u64, counter: u32) -> Option<Proof> {
        self.0
            .get(&hash)
            .copied()
            .filter(|proof| proof.limit >= counter)
    }
}

fn mate_one() -> Position {
    crate::position("6rk/8/8/8/8/8/8/6QK w - - 0 1").unwrap()
}

#[test]
fn a_warm_hit_bypasses_the_table_filter_and_skips_the_search() {
    let root = mate_one();
    let capture = Capture::default();
    let mut cold = Dfpn::try_with_sink(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (1, 1),
        Noop,
        1,
        capture.clone(),
    )
    .expect("the test's memory");
    let moves = cold.solve(&root);
    assert_eq!(moves, Some(1));
    let accepted = capture.facts();
    assert!(!accepted.is_empty());
    let mut map = std::collections::HashMap::new();
    for (key, proof) in accepted {
        map.entry(key).or_insert(proof);
    }
    let mut warm = Dfpn::try_with_sink(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (1, 1),
        Noop,
        1,
        Warm(std::sync::Arc::new(map)),
    )
    .expect("the test's memory");
    assert_eq!(warm.solve(&root), Some(1));
    assert_eq!(warm.nodes, 0, "the warm root fact settled the search");
    let checked = crate::format::encode(&root, root.turn(), |pos| {
        let key = (pos.hash(), pos.halfmoves());
        warm.winning_move(pos, &key)
    })
    .expect("warm export");
    assert_eq!(
        atomic_470m1_check::check_proof("warm-mate1", &checked.1)["valid"],
        true
    );
}

#[test]
fn a_no_hit_warm_source_keeps_the_one_thread_counters() {
    let root = mate_one();
    let mut plain = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (1, 1),
        Noop,
    )
    .expect("the test's memory");
    let moves = plain.solve(&root);
    let mut warm = Dfpn::try_with_sink(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (1, 1),
        Noop,
        1,
        Warm::default(),
    )
    .expect("the test's memory");
    assert_eq!(warm.solve(&root), moves);
    assert_eq!(
        (warm.nodes, warm.evals, warm.expansions, warm.root_numbers),
        (
            plain.nodes,
            plain.evals,
            plain.expansions,
            plain.root_numbers
        )
    );
}

#[test]
fn an_external_stop_latches_interrupted_at_the_wall_tick() {
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    let root = core_root();
    let stop = Arc::new(AtomicBool::new(false));
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(60),
        (16, 16),
        Noop,
    )
    .expect("the test's memory");
    search.set_stop(Arc::clone(&stop));
    stop.store(true, Relaxed);
    assert_eq!(search.solve(&root), None);
    assert!(search.interrupted());
    assert!(search.stopped());
    assert!(search.nodes <= 4096, "stopped at {} nodes", search.nodes);
}

#[test]
fn an_external_stop_ends_a_threaded_search() {
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    let root = core_root();
    let stop = Arc::new(AtomicBool::new(false));
    let mut search = Dfpn::try_with_threads(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(60),
        (16, 16),
        Noop,
        2,
    )
    .expect("the test's memory");
    search.set_stop(Arc::clone(&stop));
    stop.store(true, Relaxed);
    assert_eq!(search.solve(&root), None);
    assert!(search.interrupted());
    assert!(search.stopped());
    assert!(search.nodes < 100_000, "stopped at {} nodes", search.nodes);
}

#[test]
fn a_false_stop_does_not_move_the_tree() {
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    let root = core_root();
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 16),
        Noop,
    )
    .expect("the test's memory");
    search.set_stop(Arc::new(AtomicBool::new(false)));
    search.set_limit(100_000);
    let moves = search.solve(&root);
    assert_eq!(
        (
            moves,
            search.nodes,
            search.evals,
            search.expansions,
            search.root_numbers
        ),
        (None, 100_008, 1_172_228, 55_607, Some((383, 30_173)))
    );
    assert!(!search.interrupted());
}

#[test]
fn the_progress_cadence_is_settable() {
    let root = core_root();
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        Instant::now() + Duration::from_secs(10),
        (16, 16),
        Noop,
    )
    .expect("the test's memory");
    assert_eq!(search.progress_every, Duration::from_secs(1));
    search.set_progress_every(Duration::from_millis(250));
    assert_eq!(search.progress_every, Duration::from_millis(250));
    assert_eq!(
        search.next_progress,
        search.started + Duration::from_millis(250)
    );
    // The snapshot carries the same counters and fills the search reports.
    let snapshot = search.snapshot();
    assert_eq!(snapshot.nodes, search.nodes);
    assert_eq!(snapshot.evals, search.evals);
    assert_eq!(snapshot.expansions, search.expansions);
}
