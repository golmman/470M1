//! The `format` module's contract tests: the compact and JSON-line round
//! trips, the attacker header, the proof order, and the proof-source seam.
//!
//! Moved here from `format.rs` by plan 6, unedited. Provenance: adapted from
//! provari `src/format.rs` (tests); see `PROVENANCE.md`.

use super::{
    Header, ProofSource, State, decode, encode, encode_jsonl, is_capture, judge, number, strategy,
    walk, walk_source, won_at_once,
};
use crate::board::Move;
use crate::board::Position;
use crate::types::{Color, Role, castle_king_to, castle_side};
use serde_json::{Value, json};

#[cfg(test)]
fn state(pos: &Position, attacker: Color) -> State {
    judge(pos, attacker, &pos.legal_moves())
}

/// A mate in 4, in JSON lines: a quiet knight move first, so that the
/// compact format writes 6 moves.
#[cfg(test)]
pub const SMALL: &str = r#"{"moves":4,"root":"rnbqkb1r/1pp1n1pp/p2p4/3P1pN1/4p2P/2N5/PPP1PPP1/R1BQKB1R w KQkq - 0 1"}
{"fen":"rnbqkb1r/1pp1n1pp/p2p4/3P1pN1/4p2P/2N5/PPP1PPP1/R1BQKB1R w KQkq - 0 1","move":"g5f7"}
{"fen":"rnb1kb1r/1ppqnNpp/p2p4/3P1p2/4p2P/2N5/PPP1PPP1/R1BQKB1R w KQkq - 2 2","move":"c1g5"}
{"fen":"rnb1kbnr/1ppq1Npp/p2p4/3P1pB1/4p2P/2N5/PPP1PPP1/R2QKB1R w KQkq - 4 3","move":"g5e7"}
{"fen":"rnb1kb1r/1ppq1Npp/p2p2n1/3P1pB1/4p2P/2N5/PPP1PPP1/R2QKB1R w KQkq - 4 3","move":"g5e7"}
{"fen":"rnb1kb1r/1ppq1Npp/p1np4/3P1pB1/4p2P/2N5/PPP1PPP1/R2QKB1R w KQkq - 4 3","move":"g5e7"}
{"fen":"rnb1kb1r/1ppq1Npp/p2p4/5pB1/4p2P/2N5/PPP1PPP1/R2QKB1R w KQkq - 0 3","move":"g5e7"}
"#;

/// SMALL's win from the position after the attacker's first move, with the
/// defender to move there, so that the header names the attacker.
#[cfg(test)]
pub fn small_defended() -> (Header, Vec<u8>) {
    let (_, bytes) = encode_jsonl(SMALL).unwrap();
    let (header, indices) = decode(&bytes).unwrap().unwrap();
    let (root, attacker, moves) = strategy(&header, &indices).unwrap();
    let key = root.hash();
    let after = root.play(moves[&key].unwrap());
    encode(&after, attacker, |pos| {
        moves.get(&pos.hash()).copied().flatten()
    })
    .unwrap()
}

#[test]
fn reads_back_what_it_writes() {
    let (header, bytes) = encode_jsonl(SMALL).unwrap();
    assert_eq!((header.moves, header.positions), (4, 6));
    let (read, indices) = decode(&bytes).unwrap().unwrap();
    assert_eq!((read.moves, read.positions), (4, 6));
    assert_eq!(read.root, header.root);
    assert_eq!(read.attacker, None);
    let (root, attacker, moves) = strategy(&read, &indices).unwrap();
    assert_eq!(attacker, Color::White);
    let first = moves[&root.hash()].unwrap();
    assert_eq!(first.to_uci(), "g5f7");
}

#[test]
fn proves_a_win_for_the_side_not_to_move() {
    let (header, bytes) = small_defended();
    assert_eq!(
        (header.attacker, header.moves, header.positions),
        (Some(Color::White), 3, 5)
    );
    let line = r#"{"provari":1,"variant":"atomic","root":"rnbqkb1r/1pp1nNpp/p2p4/3P1p2/4p2P/2N5/PPP1PPP1/R1BQKB1R b KQkq - 1 1","attacker":"white","tablebases":0,"moves":3,"positions":5}"#;
    assert!(bytes.starts_with(format!("{line}\n").as_bytes()));
    let (read, indices) = decode(&bytes).unwrap().unwrap();
    assert_eq!(read.attacker, Some(Color::White));
    let (root, attacker, moves) = strategy(&read, &indices).unwrap();
    assert_eq!((root.turn(), attacker), (Color::Black, Color::White));
    let (_, first) = encode_jsonl(SMALL).unwrap();
    let (first, first_indices) = decode(&first).unwrap().unwrap();
    let (first_root, _, first_moves) = strategy(&first, &first_indices).unwrap();
    assert!(!moves.contains_key(&first_root.hash()));
    assert_eq!(moves.len(), first_moves.len() - 1);
    assert!(moves.iter().all(|(key, m)| first_moves.get(key) == Some(m)));
    let mut named = read;
    named.attacker = Some(Color::Black);
    let error = strategy(&named, &indices).err();
    assert_eq!(
        error.map(|error| error.to_string()).as_deref(),
        Some("the header names the side to move as the attacker")
    );
    let mut bad = line.replace("white", "red").into_bytes();
    bad.extend(&bytes[line.len()..]);
    assert_eq!(
        decode(&bad).err().map(|error| error.to_string()).as_deref(),
        Some("a bad attacker")
    );
}

/// A proof source backed by a table, as the store will be.
struct TableSource {
    moves: std::collections::HashMap<u64, Option<Move>>,
}

impl ProofSource for TableSource {
    fn winning_move(&mut self, pos: &Position) -> Option<Move> {
        self.moves.get(&pos.hash()).copied().flatten()
    }
}

fn small_strategy() -> (
    Position,
    Color,
    std::collections::HashMap<u64, Option<Move>>,
) {
    let (_, bytes) = encode_jsonl(SMALL).unwrap();
    let (header, indices) = decode(&bytes).unwrap().unwrap();
    strategy(&header, &indices).unwrap()
}

/// The seam's contract: a closure and a table-backed source are
/// interchangeable, and a source that has no move or an illegal one is
/// the walk's error, never a written proof.
#[test]
fn every_proof_source_gives_the_same_indices() {
    let (root, attacker, moves) = small_strategy();
    let (by_closure, closure_indices) = walk(&root, attacker, |pos| {
        moves.get(&pos.hash()).copied().flatten()
    })
    .unwrap();
    let source = TableSource { moves };
    let (by_table, table_indices) = walk_source(&root, attacker, source).unwrap();
    assert_eq!(closure_indices, table_indices);
    assert_eq!(by_closure.moves, by_table.moves);
    assert_eq!(by_closure.positions, by_table.positions);
    assert_eq!(by_closure.root, by_table.root);
    assert_eq!(by_closure.attacker, by_table.attacker);
}

#[test]
fn an_exhausted_source_is_a_walk_error() {
    let (root, attacker, _) = small_strategy();
    let error = walk(&root, attacker, |_| None).err();
    assert!(
        matches!(&error, Some(super::Error::Walk(message))
                if message.starts_with("no winning move recorded for ")),
        "{error:?}"
    );
}

#[test]
fn an_illegal_move_is_a_move_error() {
    let (root, attacker, _) = small_strategy();
    let error = walk(&root, attacker, |_| Some(Move::default())).err();
    assert!(
        matches!(&error, Some(super::Error::Move(message))
                if message.starts_with("the recorded move is not legal in ")),
        "{error:?}"
    );
}

/// The proof order follows the rules: checks first, then the format's
/// number, and a move that wins at once is the state `judge` reports.
#[test]
fn orders_and_judges_consistently() {
    let starts = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "rn2k2r/pp3ppp/2p5/3pP3/8/2N5/PPP2PPP/R3K2R w KQkq d6 0 1",
        "r3k2r/1P4pp/8/2pP4/8/8/p5PP/R3K2R w KQkq c6 0 1",
        "rnbqkbnr/ppppp1p1/5p2/7p/8/4PN2/PPPP1PPP/RNBQKB1R w KQkq - 0 1",
        "r3k2r/8/8/3qQ3/8/8/8/R3K2R b KQkq - 0 1",
        "8/2P5/8/3k4/8/3K4/5p2/8 w - - 0 1",
        "rnb1kb1r/p1qppp1p/1pp5/6p1/P2P1QnP/N1P2P2/1P2P1P1/R1B1KBNR b KQkq - 1 10",
        "8/8/8/8/8/2k5/8/K1B5 w - - 98 80",
    ];
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    for start in starts {
        for _ in 0..20 {
            let mut pos = Position::from_fen(start).unwrap();
            for _ in 0..80 {
                let ordered: Vec<_> = pos
                    .legal_moves()
                    .into_iter()
                    .map(|m| ((!pos.play(m).in_check(), number(&pos, m)), m))
                    .collect();
                let mut sorted = ordered.clone();
                sorted.sort_by_key(|(key, _)| *key);
                let sorted: Vec<String> = sorted.into_iter().map(|(_, m)| m.to_uci()).collect();
                let mut expected: Vec<String> = ordered.iter().map(|(_, m)| m.to_uci()).collect();
                let mut unique = expected.clone();
                unique.sort();
                unique.dedup();
                assert_eq!(unique.len(), expected.len(), "a duplicate proof number");
                expected.sort_by_key(|text| {
                    let m = Move::from_uci(&pos, text).expect("a generated move");
                    let to = if m.is_castle() {
                        let side = castle_side(m.to() < m.from());
                        castle_king_to(side, pos.turn())
                    } else {
                        m.to()
                    };
                    let promotion = match m.promotion() {
                        None => 0,
                        Some(Role::Knight) => 1,
                        Some(Role::Bishop) => 2,
                        Some(Role::Rook) => 3,
                        Some(_) => 4,
                    };
                    (
                        !pos.play(m).in_check(),
                        (m.from() as u32 * 64 + to as u32) * 5 + promotion,
                    )
                });
                assert_eq!(sorted, expected, "{start}");
                for &m in &pos.legal_moves() {
                    let next = pos.play(m);
                    assert_eq!(
                        won_at_once(&next, pos.turn(), is_capture(&pos, m), next.in_check()),
                        state(&next, pos.turn()) == State::Won,
                        "{start}"
                    );
                }
                let moves = pos.legal_moves();
                if state(&pos, pos.turn()) != State::Open || moves.is_empty() {
                    break;
                }
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                pos = pos.play(moves[(seed >> 33) as usize % moves.len()]);
            }
        }
    }
}

/// The stack of a test's walking thread.
const STACK: usize = 64 << 20;

/// A compact proof's header and moves, to tamper with, and back.
fn parts(bytes: &[u8]) -> (Value, Vec<u8>) {
    let end = bytes.iter().position(|&byte| byte == b'\n').unwrap();
    let moves = zstd::bulk::decompress(&bytes[end + 1..], 1 << 20).unwrap();
    (serde_json::from_slice(&bytes[..end]).unwrap(), moves)
}

fn assemble(header: &Value, moves: &[u8]) -> Vec<u8> {
    let mut bytes = header.to_string().into_bytes();
    bytes.push(b'\n');
    bytes.extend(zstd::bulk::compress(moves, 3).unwrap());
    bytes
}

/// Damaged versions of real proofs: the checker answers each without
/// panicking, and accepts one only where this reader walks it too; where
/// only the reader does, the checker must have found what only it looks
/// for. The checker's damaged-proof test was moved here from
/// `check.rs` by plan 7, because the comparison needs both sides.
fn checker_fuzz(proofs: &[Vec<u8>], tries: usize) -> (usize, usize) {
    let mut seed = 0x853c_49e6_748f_ea9b_u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize
    };
    let only_the_checker = [
        "a line repeats",
        "a line can repeat",
        "cannot check",
        "data after the zstd frame",
    ];
    let mut accepted = 0;
    for done in 0..tries {
        if tries >= 2_000 && done % 2_000 == 0 {
            eprintln!("{done} of {tries}, {accepted} accepted");
        }
        let base = &proofs[next() % proofs.len()];
        let (header, moves) = parts(base);
        let counted = |moves: &[u8]| {
            let mut changed = header.clone();
            changed["positions"] = json!(moves.len());
            assemble(&changed, moves)
        };
        let bytes = match next() % 9 {
            0 => {
                let mut bytes = base.clone();
                let at = next() % bytes.len();
                bytes[at] ^= 1 << (next() % 8);
                bytes
            }
            1 => base[..next() % base.len()].to_vec(),
            2 if !moves.is_empty() => {
                let mut changed = moves.clone();
                let at = next() % changed.len();
                changed[at] = (next() % 48) as u8;
                assemble(&header, &changed)
            }
            3 if !moves.is_empty() => {
                let mut fewer = moves.clone();
                fewer.remove(next() % moves.len());
                counted(&fewer)
            }
            4 => {
                let mut more = moves.clone();
                more.insert(next() % (moves.len() + 1), (next() % 8) as u8);
                counted(&more)
            }
            5 => {
                let mut changed = header.clone();
                let claimed = changed["moves"].as_u64().unwrap();
                changed["moves"] = json!(claimed.saturating_sub(1));
                assemble(&changed, &moves)
            }
            6 if moves.len() > 1 => {
                let mut swapped = moves.clone();
                swapped.swap(next() % moves.len(), next() % moves.len());
                assemble(&header, &swapped)
            }
            7 => {
                let mut changed = header.clone();
                match next() % 3 {
                    0 => changed["attacker"] = json!("white"),
                    1 => changed["attacker"] = json!("black"),
                    _ => {
                        changed.as_object_mut().unwrap().remove("attacker");
                    }
                }
                assemble(&changed, &moves)
            }
            _ => {
                let mut changed = header.clone();
                let root = changed["root"].as_str().unwrap();
                let root = if root.contains(" w ") {
                    root.replacen(" w ", " b ", 1)
                } else {
                    root.replacen(" b ", " w ", 1)
                };
                changed["root"] = json!(root);
                assemble(&changed, &moves)
            }
        };
        // Each walk in a thread with the stack it has in use.
        let (checked, read) = std::thread::scope(|scope| {
            let checking = std::thread::Builder::new()
                .stack_size(STACK)
                .spawn_scoped(scope, || {
                    let line = atomic_470m1_check::check_proof("damaged", &bytes);
                    if line["valid"].as_bool() == Some(true) {
                        Ok(())
                    } else {
                        Err(line["error"].as_str().unwrap_or("").to_owned())
                    }
                })
                .unwrap();
            let reading = std::thread::Builder::new()
                .stack_size(STACK)
                .spawn_scoped(scope, || match decode(&bytes) {
                    Ok(Some((header, moves))) => strategy(&header, &moves).is_ok(),
                    _ => false,
                })
                .unwrap();
            (checking.join().unwrap(), reading.join().unwrap())
        });
        match (&checked, read) {
            (Ok(_), true) => accepted += 1,
            (Ok(_), false) => panic!("the checker accepts what the reader cannot walk"),
            (Err(error), true) => {
                assert!(
                    only_the_checker
                        .iter()
                        .any(|start| error.starts_with(start)),
                    "only the reader accepts: {error}"
                );
            }
            (Err(_), false) => {}
        }
    }
    (tries, accepted)
}

#[test]
fn the_checker_answers_damaged_proofs_as_the_reader_does() {
    let (_, small) = encode_jsonl(SMALL).unwrap();
    let proofs = [small, small_defended().1];
    let (tries, accepted) = checker_fuzz(&proofs, 400);
    // Some changed moves still prove the win, if otherwise.
    assert!(
        accepted > 0 && accepted < tries / 2,
        "{accepted} of {tries}"
    );
}
