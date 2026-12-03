//! The `moves` module's contract tests: legality against the position, the
//! exploded, check, exposure and threat judgements, en passant explosions and
//! the reply count.
//!
//! Moved here from `moves.rs` by plan 6, unedited. Provenance: adapted from
//! provari `src/moves.rs` (tests); see `PROVENANCE.md`.

use super::{Mover, exploding_capture, has_legal_move, replies};
use crate::board::{Move, Position};
use crate::types::{Bitboard, BitboardExt, Color, Role, Square, attacks};

/// How many of the other side's pieces `side` could take to explode its
/// king: the plain count the scoring has to match.
fn exploding_captures(pos: &Position, side: Color) -> u32 {
    let Some(king) = pos.king(side.flip()) else {
        return 0;
    };
    let own = pos
        .king(side)
        .map_or(Bitboard::EMPTY, attacks::king_attacks);
    let capturers = pos.by_color(side) & !pos.by_role(Role::Commoner);
    (attacks::king_attacks(king) & pos.by_color(side.flip()) & !own)
        .squares()
        .filter(|&target| (pos.attackers_to(target, pos.occupied()) & capturers).any())
        .count() as u32
}

fn pushed(pos: &Position, from: Square, to: Square) -> Move {
    *pos.pseudo_legal()
        .as_slice()
        .iter()
        .find(|m| m.from() == from && m.to() == to)
        .expect("a push in the list")
}

/// An en passant capture whose blast takes the commoner beside the passed
/// square: both helpers see it, and the witness is legal.
#[test]
fn en_passant_explosion() {
    for (fen, (from, to), passed, (witness_from, witness_to)) in [
        (
            "8/6kp/8/6P1/8/8/8/K7 b - - 0 1",
            (Square::H7, Square::H5),
            Square::H6,
            (Square::G5, Square::H6),
        ),
        (
            "k7/8/8/8/6p1/6K1/7P/8 w - - 0 1",
            (Square::H2, Square::H4),
            Square::H3,
            (Square::G4, Square::H3),
        ),
    ] {
        let pos = Position::from_fen(fen).unwrap();
        let mover = Mover::new(&pos);
        let m = pushed(&pos, from, to);
        assert!(mover.legal(m), "{fen}");
        let effect = mover.effect(m);
        assert!(pos.is_double_push(m), "{fen}");
        assert!(mover.exposes(m, &effect), "{fen}");
        let child = pos.play(m);
        assert_eq!(child.maybe_ep_square(), Some(passed), "{fen}");
        let witness = exploding_capture(&child, child.turn()).expect("an explosion");
        assert_eq!(
            (witness.from(), witness.to()),
            (witness_from, witness_to),
            "{fen}"
        );
        assert!(witness.is_en_passant(), "{fen}");
        assert!(Mover::new(&child).legal(witness), "{fen}");
        assert!(
            child.play(witness).king(child.turn().flip()).is_none(),
            "{fen}"
        );
    }
}

/// No taker, and a passed square beside both commoners: no explosion.
#[test]
fn en_passant_explosion_negatives() {
    let quiet = Position::from_fen("8/6kp/8/8/8/8/8/K7 b - - 0 1").unwrap();
    let mover = Mover::new(&quiet);
    let m = pushed(&quiet, Square::H7, Square::H5);
    let effect = mover.effect(m);
    assert!(quiet.is_double_push(m));
    assert_eq!(quiet.play(m).maybe_ep_square(), Some(Square::H6));
    assert!(!mover.exposes(m, &effect));
    assert!(exploding_capture(&quiet.play(m), Color::White).is_none());

    let both = Position::from_fen("8/8/8/8/2k1p3/8/3PK3/8 w - - 0 1").unwrap();
    let mover = Mover::new(&both);
    let m = pushed(&both, Square::D2, Square::D4);
    let effect = mover.effect(m);
    assert!(both.is_double_push(m));
    assert!(!mover.exposes(m, &effect));
    let child = both.play(m);
    assert_eq!(child.maybe_ep_square(), Some(Square::D3));
    assert!(exploding_capture(&child, Color::Black).is_none());
}

/// A piece target beside their commoner is found before the en passant
/// explosion. Witness order is proof contract.
#[test]
fn en_passant_witness_order() {
    let pos = Position::from_fen("8/6kp/5n2/6P1/4N3/8/8/K7 b - - 0 1").unwrap();
    let m = pushed(&pos, Square::H7, Square::H5);
    let witness = exploding_capture(&pos.play(m), Color::White).expect("an explosion");
    assert_eq!(witness.to(), Square::F6);
    assert!(!witness.is_en_passant());
}

/// The check-aware cached context agrees with the check-blind position
/// query on in-check nodes: a slider's block ray, a knight and a double
/// check, castling in check, and en passant left to the oracle.
#[test]
fn evasion_context_matches_position_legal() {
    for fen in [
        "4k3/8/8/8/4r3/8/8/R2BK3 w - - 0 1",
        "4k3/8/8/8/8/5n2/8/R3K3 w - - 0 1",
        "4k3/8/8/8/4r3/5n2/8/R3K2R w KQ - 0 1",
        "4r1k1/8/8/8/8/8/8/4K2R w K - 0 1",
        "k7/r5K1/8/3Pp3/8/8/8/8 w - e6 0 1",
    ] {
        let pos = Position::from_fen(fen).unwrap();
        assert!(pos.in_check(), "{fen} is not in check");
        let mover = Mover::new(&pos);
        for &m in pos.pseudo_legal().as_slice() {
            assert_eq!(mover.legal(m), pos.legal(m), "{m:?} in {fen}");
        }
    }
}

/// The checkers computation cached by `Mover` agrees with the position it
/// was built from: quiet positions, a slider and a knight check, a double
/// check, castling in check, a touched-king position and en passant.
#[test]
fn mover_in_check_matches_position() {
    for fen in [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "rn2k2r/pp3ppp/2p5/3pP3/8/2N5/PPP2PPP/R3K2R w KQkq d6 0 1",
        "r3k2r/8/8/3qQ3/8/8/8/R3K2R b KQkq - 0 1",
        "4k3/8/8/8/4r3/8/8/R2BK3 w - - 0 1",
        "4k3/8/8/8/8/5n2/8/R3K3 w - - 0 1",
        "4k3/8/8/8/4r3/5n2/8/R3K2R w KQ - 0 1",
        "4r1k1/8/8/8/8/8/8/4K2R w K - 0 1",
        "k7/r5K1/8/3Pp3/8/8/8/8 w - e6 0 1",
        "8/6kp/5n2/6P1/4N3/8/8/K7 b - - 0 1",
    ] {
        let pos = Position::from_fen(fen).unwrap();
        assert_eq!(Mover::new(&pos).in_check(), pos.in_check(), "{fen}");
    }
}

/// Random games, checking every move's scoring against the position it
/// leads to, and the move list against the search's own helpers.
#[test]
fn matches_the_played_positions() {
    let starts = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "rn2k2r/pp3ppp/2p5/3pP3/8/2N5/PPP2PPP/R3K2R w KQkq d6 0 1",
        "r3k2r/1P4pp/8/2pP4/8/8/p5PP/R3K2R w KQkq c6 0 1",
        "rnbqkbnr/ppppp1p1/5p2/7p/8/4PN2/PPPP1PPP/RNBQKB1R w KQkq - 0 1",
        "r3k2r/8/8/3qQ3/8/8/8/R3K2R b KQkq - 0 1",
        "8/2P5/8/3k4/8/3K4/5p2/8 w - - 0 1",
        "rnb1kb1r/p1qppp1p/1pp5/6p1/P2P1QnP/N1P2P2/1P2P1P1/R1B1KBNR b KQkq - 1 10",
        "8/6kp/8/6P1/8/8/8/K7 b - - 0 1",
        "k7/8/8/8/6p1/6K1/7P/8 w - - 0 1",
        "8/6kp/8/8/8/8/8/K7 b - - 0 1",
        "8/8/8/8/2k1p3/8/3PK3/8 w - - 0 1",
        "8/6kp/5n2/6P1/4N3/8/8/K7 b - - 0 1",
    ];
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut moves = 0;
    for start in starts {
        for _ in 0..150 {
            let mut pos = Position::from_fen(start).unwrap();
            for _ in 0..150 {
                let mover = Mover::new(&pos);
                let us = pos.turn();
                let threat_before = exploding_capture(&pos, us).is_some();
                let fen = pos.to_fen();
                let mut legal = Vec::new();
                for &m in pos.pseudo_legal().as_slice() {
                    assert_eq!(mover.legal(m), pos.legal(m), "{m:?} in {fen}");
                    if !pos.legal(m) {
                        continue;
                    }
                    legal.push(m);
                    moves += 1;
                    let effect = mover.effect(m);
                    let next = pos.play(m);
                    assert_eq!(mover.effect(m).hash, next.hash(), "{m:?} in {fen}");
                    let exploded = next.king(us.flip()).is_none();
                    assert_eq!(mover.explodes_them(&effect), exploded, "{m:?} in {fen}");
                    if exploded {
                        continue;
                    }
                    let check = mover.gives_check(m, &effect);
                    assert_eq!(check, next.in_check(), "{m:?} in {fen}");
                    let exposed = exploding_capture(&next, us.flip()).is_some();
                    assert_eq!(mover.exposes(m, &effect), exposed, "{m:?} in {fen}");
                    if !threat_before {
                        let threats = exploding_captures(&next, us);
                        assert_eq!(mover.threats(m, &effect), threats, "{m:?} in {fen}");
                    }
                    // A plain move neither checks nor adds a threat.
                    if mover.plain(m) {
                        assert!(!check, "{m:?} in {fen}");
                        let threats = exploding_captures(&next, us);
                        assert!(threat_before || threats == 0, "{m:?} in {fen}");
                    }
                    let any = !next.legal_moves().is_empty();
                    assert_eq!(has_legal_move(&next), any, "{m:?} in {fen}");
                    // After a check, where the search counts them: the
                    // replies that do not let us explode their king at
                    // once, or that explode ours, as the threat replay
                    // and the scoring count them.
                    if check {
                        let safe = next
                            .legal_moves()
                            .into_iter()
                            .filter(|&reply| {
                                let after = next.play(reply);
                                after.king(us).is_none() || exploding_capture(&after, us).is_none()
                            })
                            .count() as u32;
                        for most in [1, 8] {
                            let counted = (any, safe.min(most));
                            assert_eq!(replies(&next, most), counted, "{m:?} in {fen}");
                        }
                    }
                }
                if legal.is_empty() || pos.king(us.flip()).is_none() {
                    break;
                }
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                pos = pos.play(legal[(seed % legal.len() as u64) as usize]);
            }
        }
    }
    assert!(moves > 200_000, "{moves}");
}
