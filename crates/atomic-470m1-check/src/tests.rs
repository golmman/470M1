use super::{Checker, Limits, check, check_bytes, parse};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// `format::tests::SMALL`, the JSON-lines proof the fixtures are built from.
const SMALL: &str = include_str!("../tests/fixtures/small.jsonl");

/// `SMALL` in the compact format, as the prover writes it.
fn compact() -> Vec<u8> {
    include_bytes!("../tests/fixtures/small.pvr").to_vec()
}

fn compact_verdict(bytes: &[u8]) -> Result<(usize, u64), String> {
    check_bytes(bytes, Limits::default())
        .map(|(won, length, _)| (won, length.as_u64().unwrap()))
        .map_err(|error| error.to_string())
}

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

#[test]
fn accepts_a_compact_proof() {
    assert_eq!(compact_verdict(&compact()).map(|(_, length)| length), Ok(4));
    // The same proof in JSON lines.
    assert_eq!(
        check(SMALL, None).map(|(_, length, _)| length),
        Ok(json!(4))
    );
}

/// A win for the side not to move: the header names the attacker, and
/// the walk starts with the defences.
#[test]
fn accepts_a_proof_for_the_side_not_to_move() {
    let bytes: &[u8] = include_bytes!("../tests/fixtures/small-defended.pvr");
    let (won, _) = compact_verdict(&compact()).unwrap();
    assert_eq!(compact_verdict(bytes), Ok((won - 1, 3)));
    // The check of `settles_a_check_that_wins_in_two` played: both king
    // moves let the bishop explode the king, so nothing is written.
    let root = "rnbq1b1r/pp1pk2p/2pBppp1/8/3PP3/2N5/PPP2P1P/R2QKB1R b KQ - 1 1";
    let header = json!({
        "provari": 1, "variant": "atomic", "root": root, "attacker": "white",
        "tablebases": 0, "moves": 1, "positions": 0,
    });
    assert_eq!(compact_verdict(&assemble(&header, &[])), Ok((2, 1)));
    let (header, moves) = parts(bytes);
    for (attacker, start) in [
        (
            json!("black"),
            "the header names the side to move as the attacker",
        ),
        (json!("red"), "a bad attacker in the header"),
        (json!(1), "a bad attacker in the header"),
    ] {
        let mut changed = header.clone();
        changed["attacker"] = attacker;
        let error = compact_verdict(&assemble(&changed, &moves)).unwrap_err();
        assert!(error.starts_with(start), "{error}");
    }
    // Without it, the side to move attacks, and the moves prove nothing.
    let mut unnamed = header.clone();
    unnamed.as_object_mut().unwrap().remove("attacker");
    assert!(compact_verdict(&assemble(&unnamed, &moves)).is_err());
}

/// A compact proof with its root's 50-move counter set to `counter`.
fn at_counter(bytes: &[u8], counter: u32) -> Vec<u8> {
    let (mut header, moves) = parts(bytes);
    let root = header["root"].as_str().unwrap().to_owned();
    let mut fields: Vec<String> = root.split(' ').map(str::to_owned).collect();
    fields[4] = counter.to_string();
    header["root"] = json!(fields.join(" "));
    assemble(&header, &moves)
}

/// The counter a proof reports for its root is, for these proofs, the
/// highest the root may have: the same proof checks there, as it does at
/// its own counter, and not one above. JSON lines give their moves by
/// position and counter, so only the root's own counter.
#[test]
fn reports_the_highest_counter_its_root_may_have() {
    let shown =
        |bytes: &[u8]| check_bytes(bytes, Limits::default()).map_err(|error| error.to_string());
    let root = "rnbq1b1r/pp1pk2p/2p1ppp1/8/3PPB2/2N5/PPP2P1P/R2QKB1R w KQ - 0 1";
    let header = json!({
        "provari": 1, "variant": "atomic", "root": root,
        "tablebases": 0, "moves": 2, "positions": 0,
    });
    // The furthest any line of each goes before its first capture or pawn
    // move, to a position that must not be over: 6 plies from SMALL's
    // root, at 0, 5 from the position after its first move, at 1, and 2
    // from the check that wins in two.
    for (bytes, highest) in [
        (compact(), 93),
        (
            include_bytes!("../tests/fixtures/small-defended.pvr").to_vec(),
            94,
        ),
        (assemble(&header, &[]), 97),
    ] {
        let (won, length, counter) = shown(&bytes).unwrap();
        assert_eq!(counter, highest);
        assert_eq!(
            shown(&at_counter(&bytes, highest)),
            Ok((won, length, highest))
        );
        let error = shown(&at_counter(&bytes, highest + 1)).unwrap_err();
        assert!(!error.starts_with("cannot check"), "{error}");
    }
    for clock in [0, 97] {
        let text = proof(clock).join("\n");
        assert_eq!(
            check(&text, None)
                .map(|(.., counter)| counter)
                .map_err(|error| error.to_string()),
            Ok(clock)
        );
    }
}

#[test]
fn settles_a_check_that_wins_in_two() {
    let root = "rnbq1b1r/pp1pk2p/2p1ppp1/8/3PPB2/2N5/PPP2P1P/R2QKB1R w KQ - 0 1";
    let header = json!({
        "provari": 1, "variant": "atomic", "root": root,
        "tablebases": 0, "moves": 2, "positions": 0,
    });
    assert_eq!(compact_verdict(&assemble(&header, &[])), Ok((1, 2)));
}

#[test]
fn rejects_damaged_compact_proofs() {
    let good = compact();
    let (header, moves) = parts(&good);
    assert_eq!(moves.len(), 6);
    let rejected = |bytes: &[u8], start: &str| {
        let error = compact_verdict(bytes).unwrap_err();
        assert!(error.starts_with(start), "{error}");
    };
    rejected(&good[..good.len() - 1], "a damaged zstd frame");
    let mut longer = good.clone();
    longer.push(0);
    rejected(&longer, "data after the zstd frame");
    // A bit flipped in zstd's checksum, which the prover writes.
    let mut flipped = good.clone();
    let last = flipped.len() - 2;
    flipped[last] ^= 1;
    rejected(&flipped, "a damaged zstd frame");
    for (key, value, start) in [
        ("positions", json!(5), "6 moves where the header says 5"),
        ("positions", json!(7), "6 moves where the header says 7"),
        ("positions", json!(200_000_000), "cannot check: more than"),
        ("moves", json!(5), "the proof takes 4 moves, not 5"),
        ("provari", json!(2), "format version 2"),
        ("variant", json!("chess"), "variant"),
        (
            "root",
            json!("8/8/8/8/8/8/8/8 w - - 0 1"),
            "an illegal position",
        ),
        ("tablebases", json!(5), "cannot check"),
    ] {
        let mut changed = header.clone();
        changed[key] = value;
        rejected(&assemble(&changed, &moves), start);
    }
    let mut extra = header.clone();
    extra["note"] = json!(1);
    rejected(&assemble(&extra, &moves), "the header's fields");
    let mut missing = header.clone();
    missing.as_object_mut().unwrap().remove("moves");
    rejected(&assemble(&missing, &moves), "the header's fields");
    let mut far = moves.clone();
    far[0] = 120;
    rejected(&assemble(&header, &far), "move 120 of");
    let mut long = vec![moves[0] | 128, 0];
    long.extend(&moves[1..]);
    rejected(&assemble(&header, &long), "a move not in its shortest form");
    let mut more = moves.clone();
    more.push(0);
    let mut counted = header.clone();
    counted["positions"] = json!(7);
    rejected(
        &assemble(&counted, &more),
        "1 of the proof's moves are left over",
    );
}

#[test]
fn keeps_to_its_limits() {
    let at_once = Limits {
        seconds: Some(0.0),
        compact_only: false,
    };
    let error = check_bytes(&compact(), at_once).unwrap_err().to_string();
    assert!(
        error.starts_with("cannot check: it takes longer"),
        "{error}"
    );
    let compact_only = Limits {
        seconds: None,
        compact_only: true,
    };
    let error = check_bytes(SMALL.as_bytes(), compact_only)
        .unwrap_err()
        .to_string();
    assert_eq!(error, "not in the compact format");
    // A small frame that would fill far more than its header's moves
    // can: the checker reads only as far as they could reach.
    let (mut header, _) = parts(&compact());
    header["positions"] = json!(1_000_000);
    let bomb = assemble(&header, &vec![0; 10_000_000]);
    assert!(bomb.len() < 2_000);
    let error = compact_verdict(&bomb).unwrap_err();
    assert!(error.starts_with("more moves than the header's"), "{error}");
}

/// A check after which both king moves let the bishop explode the king.
fn proof(clock: u32) -> Vec<String> {
    let after = clock + 2;
    vec![
        format!(
            r#"{{"moves":2,"root":"rnbq1b1r/pp1pk2p/2p1ppp1/8/3PPB2/2N5/PPP2P1P/R2QKB1R w KQ - {clock} 1"}}"#
        ),
        format!(
            r#"{{"fen":"rnbq1b1r/pp1pk2p/2p1ppp1/8/3PPB2/2N5/PPP2P1P/R2QKB1R w KQ - {clock} 1","move":"f4d6"}}"#
        ),
        format!(
            r#"{{"fen":"rnbqkb1r/pp1p3p/2pBppp1/8/3PP3/2N5/PPP2P1P/R2QKB1R w KQ - {after} 2","move":"d6f8"}}"#
        ),
        format!(
            r#"{{"fen":"rnbq1b1r/pp1p1k1p/2pBppp1/8/3PP3/2N5/PPP2P1P/R2QKB1R w KQ - {after} 2","move":"d6f8"}}"#
        ),
    ]
}

fn verdict(lines: &[String]) -> Result<usize, String> {
    check(&lines.join("\n"), None)
        .map(|(won, ..)| won)
        .map_err(|error| error.to_string())
}

#[test]
fn accepts_a_win() {
    assert_eq!(verdict(&proof(0)), Ok(3));
    // The defences reach counter 99, where the game still goes on.
    assert_eq!(verdict(&proof(97)), Ok(3));
}

#[test]
fn finds_the_explosions_left_out() {
    assert_eq!(verdict(&proof(0)[..2]), Ok(3));
    assert_eq!(verdict(&proof(97)[..3]), Ok(3));
}

#[test]
fn rejects_a_missing_move() {
    let lines = [proof(0)[0].clone(), proof(0)[2].clone()];
    let error = verdict(&lines).unwrap_err();
    assert!(error.starts_with("the proof has no move for"), "{error}");
}

#[test]
fn rejects_an_illegal_move() {
    let mut lines = proof(0);
    lines[1] = lines[1].replace("f4d6", "f4d7");
    let error = verdict(&lines).unwrap_err();
    assert!(error.starts_with("f4d7 is not legal"), "{error}");
}

#[test]
fn rejects_the_50_move_limit() {
    for lines in [&proof(98)[..], &proof(98)[..2]] {
        let error = verdict(lines).unwrap_err();
        assert!(error.starts_with("the 50-move limit is reached"), "{error}");
    }
}

#[test]
fn checks_a_root_draw_before_a_zeroing_capture() {
    for clock in [99, 100] {
        let root = format!("rnbqkb1r/pp1p3p/2pBppp1/8/3PP3/2N5/PPP2P1P/R2QKB1R w KQ - {clock} 2");
        let lines = [
            serde_json::json!({"root":root, "moves":1}).to_string(),
            serde_json::json!({"fen":root, "move":"d6f8"}).to_string(),
        ];
        // With the explosion written out, and left for the checker.
        for lines in [&lines[..], &lines[..1]] {
            let result = verdict(lines);
            if clock == 99 {
                assert_eq!(result, Ok(1));
            } else {
                assert!(
                    result
                        .unwrap_err()
                        .starts_with("the 50-move limit is reached")
                );
            }
        }
    }
}

#[test]
fn rejects_a_line_that_can_repeat() {
    let fens = [
        "4k3/8/8/8/8/8/8/4K3 w - - 0 1",
        "4k3/8/8/8/8/8/8/3K4 b - - 1 1",
        "3k4/8/8/8/8/8/8/3K4 w - - 2 2",
    ];
    let mut checker = Checker {
        attacker: shakmaty::Color::White,
        ids: HashMap::new(),
        places: Vec::new(),
        moves: HashMap::new(),
        won: HashSet::new(),
        edges: Vec::new(),
        deadline: None,
        visits: 0,
        depth: 0,
    };
    let ids: Vec<u32> = fens
        .iter()
        .map(|fen| checker.id(&parse(fen).unwrap()))
        .collect();
    checker.edges[ids[0] as usize].push(ids[1]);
    checker.edges[ids[1] as usize].push(ids[2]);
    assert!(checker.check_repetitions().is_ok());
    checker.edges[ids[2] as usize].push(ids[0]);
    let error = checker.check_repetitions().unwrap_err().to_string();
    assert!(error.starts_with("a line can repeat"), "{error}");
}

/// An out-of-range worker count is an error, never a panic.
#[test]
fn refuses_zero_workers() {
    let options = super::CheckOptions {
        workers: 0,
        seconds: None,
        compact_only: false,
    };
    assert!(super::check_paths(&[std::path::PathBuf::from("proof.pvr")], options).is_err());
}
