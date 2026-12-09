// Throwaway micro-bench of the atomic-movegen calls the 470MI hot path uses,
// on the 12 long-cell FENs. Not criterion: each measurement is a tight loop
// timed with Instant, median of 5 batches.
use atomic_movegen::{
    Board, Counts, EnPassantMode, MoveList, StateInfo, movegen,
};
use std::ops::ControlFlow;
use std::hint::black_box;
use std::time::Instant;

const FENS: &[(&str, &str)] = &[
    ("1051b3d28a27", "rnbq1rk1/p2p2pp/2p1pp1n/1p6/3PP1PP/2NB4/PPP2P2/R1BQK2R w KQ - 0 1"),
    ("18985b7b1ff9", "rnbqk1nr/p2pp2p/2p3p1/1p2Pp2/3P4/2NB4/PPP2PPP/R1BQK2R w KQkq - 0 1"),
    ("1afa6ba696a7", "rnbqkb1r/pppp2pp/5n2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1"),
    ("61e7a0c5244b", "r1bqkbnr/pppp2pp/n7/3P1pN1/4p3/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1"),
    ("69b38a99ef0a", "rnb1kbnr/pp2p1pp/2pq1p2/3p2N1/3PP3/2N5/PPP2PPP/R1BQKB1R w KQkq - 0 1"),
    ("889610a7f3d7", "rnbqkbnr/pppp3p/6p1/3P1pN1/4p3/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1"),
    ("8ac94bdaadd9", "rnb1kbnr/pppp2pp/8/4pp2/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1"),
    ("b9a7ed7eb368", "rnbqkbnr/p1pp2pp/8/1p1P1pN1/4p3/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1"),
    ("c2bf494a61e0", "rnb1kbnr/ppppq1pp/8/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1"),
    ("db6a741c723f", "rnb1kbnr/pppp2pp/5q2/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1"),
    ("dd3f89766a40", "rnbqkbnr/pp1p2pp/2p5/3P1pN1/4p3/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1"),
    ("dfc0cc9f9cf8", "rnbqkb1r/pp2p2p/2p2pp1/3P1n2/4P1P1/2N5/PPP2P1P/R1BQKB1R w KQkq - 0 1"),
];

fn med5(mut f: impl FnMut() -> u128) -> f64 {
    let mut v: Vec<u128> = (0..5).map(|_| f()).collect();
    v.sort();
    v[2] as f64
}

fn main() {
    println!("| cell | pseudo_gen ns | legal_gen ns | state+context ns | legal(m) ns/move | child_effect ns/move | do_move+hash ns/move | checkers ns | outcome_with ns | perft3 nodes/s |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    for (id, fen) in FENS {
        let board = Board::from_fen(fen).unwrap();

        // pseudo-legal move list (search's `pseudo_legal`)
        let pseudo_ns = med5(|| {
            let t = Instant::now();
            let mut n = 0u32;
            for _ in 0..1000 {
                let mut list = MoveList::new();
                movegen::for_each_pseudo_legal(black_box(&board), &mut |m| {
                    list.push(m);
                    ControlFlow::<()>::Continue(())
                });
                n += list.as_slice().len() as u32;
            }
            black_box(n);
            t.elapsed().as_nanos() / 1000
        });

        // full legal movegen
        let legal_gen_ns = med5(|| {
            let t = Instant::now();
            let mut n = 0u32;
            for _ in 0..1000 {
                let mut list = MoveList::new();
                movegen::generate_legal(black_box(&board), &mut list);
                n += list.as_slice().len() as u32;
            }
            black_box(n);
            t.elapsed().as_nanos() / 1000
        });

        // Mover::new's crate part: populate_state + counts + legality_context
        let ctx_ns = med5(|| {
            let t = Instant::now();
            for _ in 0..1000 {
                let mut state = StateInfo::new();
                black_box(&board).populate_state(&mut state);
                let counts = Counts::from(&state);
                let ctx = board.legality_context_with_state(counts, &state);
                black_box(ctx);
            }
            t.elapsed().as_nanos() / 1000
        });

        // per-move calls over the position's pseudo-legal moves
        let mut moves = MoveList::new();
        movegen::for_each_pseudo_legal(&board, &mut |m| {
            moves.push(m);
            ControlFlow::<()>::Continue(())
        });
        let nmv = moves.as_slice().len() as u128;

        let mut state = StateInfo::new();
        board.populate_state(&mut state);
        let counts = Counts::from(&state);
        let ctx = board.legality_context_with_state(counts, &state);
        let occupied = board.occupied();

        let legal_per_move = med5(|| {
            let t = Instant::now();
            let mut k = 0u32;
            for _ in 0..1000 {
                for &m in moves.as_slice() {
                    k += ctx.legal(black_box(m)) as u32;
                }
            }
            black_box(k);
            t.elapsed().as_nanos() / (1000 * nmv)
        });

        let effect_per_move = med5(|| {
            let t = Instant::now();
            let mut k = 0u64;
            for _ in 0..1000 {
                for &m in moves.as_slice() {
                    if let Some(e) = board.child_effect_with_occupancy(
                        black_box(m), occupied, counts, EnPassantMode::Legal,
                    ) {
                        k ^= e.key;
                    }
                }
            }
            black_box(k);
            t.elapsed().as_nanos() / (1000 * nmv)
        });

        // copy-make: do_move on a clone + hash_with (search's `play`)
        let play_per_move = med5(|| {
            let t = Instant::now();
            let mut k = 0u64;
            for _ in 0..200 {
                for &m in moves.as_slice() {
                    if ctx.legal(m) {
                        let mut b = board.clone();
                        let mut st = StateInfo::new();
                        b.do_move(black_box(m), &mut st);
                        k ^= b.hash_with(EnPassantMode::Legal);
                    }
                }
            }
            black_box(k);
            t.elapsed().as_nanos() / (200 * nmv)
        });

        let checkers_ns = med5(|| {
            let t = Instant::now();
            let mut k = 0u64;
            for _ in 0..1000 {
                k ^= black_box(&board).checkers().0;
            }
            black_box(k);
            t.elapsed().as_nanos() / 1000
        });

        let outcome_ns = med5(|| {
            let t = Instant::now();
            let mut k = 0u32;
            for _ in 0..1000 {
                k += black_box(&board).outcome_with(&state, true).is_some() as u32;
            }
            black_box(k);
            t.elapsed().as_nanos() / 1000
        });

        // perft(3) with do/undo over legal moves
        fn perft(b: &mut Board, d: u32) -> u64 {
            if d == 0 {
                return 1;
            }
            let mut list = MoveList::new();
            let mut st = StateInfo::new();
            b.populate_state(&mut st);
            movegen::generate_legal_with_state(b, &st, &mut list);
            if d == 1 {
                return list.as_slice().len() as u64;
            }
            let mut n = 0;
            for &m in list.as_slice() {
                let mut st2 = StateInfo::new();
                b.do_move(m, &mut st2);
                n += perft(b, d - 1);
                b.undo_move(m, &st2);
            }
            n
        }
        let t = Instant::now();
        let mut b = board.clone();
        let pn = perft(&mut b, 3);
        let perft_s = t.elapsed().as_secs_f64();
        let perft_rate = pn as f64 / perft_s;

        println!(
            "| {id} | {pseudo_ns:.0} | {legal_gen_ns:.0} | {ctx_ns:.0} | {legal_per_move:.1} | {effect_per_move:.1} | {play_per_move:.0} | {checkers_ns:.1} | {outcome_ns:.1} | {perft_rate:.3e} |"
        );
    }
}
