//! Checkpoint format, validation and exact-resume tests.

use std::time::Duration;

use super::*;
use crate::dfpn::{Dfpn, Hand, SolveOutcome};
use crate::position;
use crate::progress::Noop;

const CORE: &str = "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1";

fn meta(
    root: &Position,
    memory_mb: usize,
    table_mb: usize,
    proofs_mb: usize,
    memo_mb: usize,
) -> CheckpointMeta {
    CheckpointMeta {
        root_fen: root.to_fen(),
        attacker: CheckpointMeta::attacker_name(root),
        guide: "hand".into(),
        grade: false,
        seed: 0,
        model_digest: String::new(),
        network_digest: String::new(),
        memory_mb,
        table_mb,
        proofs_mb,
        memo_mb,
        eval_limit: None,
        move_limit: None,
        db_path: None,
        db_prefix_bytes: 0,
        db_prefix_entries: 0,
    }
}

fn proof_bytes<G: Guide>(search: &Dfpn<G>, root: &Position) -> Vec<u8> {
    crate::format::encode(root, root.turn(), |pos| {
        let key = (pos.hash(), pos.halfmoves());
        search.winning_move(pos, &key)
    })
    .unwrap()
    .1
}

#[test]
fn paused_resume_matches_uninterrupted_and_generations_round_trip() {
    let root = position(CORE).unwrap();
    let memory = (4, 4);
    let expected = meta(&root, 8, 4, 4, 0);
    let mut reference = Dfpn::try_new(
        &root,
        Hand,
        crate::clock::Instant::now() + Duration::from_secs(30),
        memory,
        Noop,
    )
    .unwrap();
    let wanted = reference.solve(&root);
    let want_counters = (
        wanted,
        reference.nodes,
        reference.evals,
        reference.expansions,
        reference.root_numbers,
    );
    let want_proof = proof_bytes(&reference, &root);

    let mut first = Dfpn::try_new(
        &root,
        Hand,
        crate::clock::Instant::now() + Duration::from_secs(30),
        memory,
        Noop,
    )
    .unwrap();
    first.enable_resumable(Some(Duration::ZERO));
    assert_eq!(first.solve_or_pause(&root), SolveOutcome::Paused);
    assert!(first.nodes > 0 && first.nodes < want_counters.1);
    let mut bytes = Vec::new();
    first.write_checkpoint(&expected, 1, &mut bytes).unwrap();

    let mut second = Dfpn::try_new(
        &root,
        Hand,
        crate::clock::Instant::now() + Duration::from_secs(30),
        memory,
        Noop,
    )
    .unwrap();
    second
        .restore_checkpoint(&expected, &mut &bytes[..], bytes.len() as u64)
        .unwrap();
    second.enable_resumable(Some(Duration::ZERO));
    assert_eq!(second.solve_or_pause(&root), SolveOutcome::Paused);
    let mut bytes2 = Vec::new();
    second.write_checkpoint(&expected, 2, &mut bytes2).unwrap();
    assert!(bytes2 != bytes || second.nodes > first.nodes);

    let mut third = Dfpn::try_new(
        &root,
        Hand,
        crate::clock::Instant::now() + Duration::from_secs(30),
        memory,
        Noop,
    )
    .unwrap();
    third
        .restore_checkpoint(&expected, &mut &bytes2[..], bytes2.len() as u64)
        .unwrap();
    third.enable_resumable(None);
    let got = match third.solve_or_pause(&root) {
        SolveOutcome::Finished(moves) => moves,
        SolveOutcome::Paused => panic!("unexpected pause without a cadence"),
    };
    let got_counters = (
        got,
        third.nodes,
        third.evals,
        third.expansions,
        third.root_numbers,
    );
    assert_eq!(got_counters, want_counters);
    assert_eq!(proof_bytes(&third, &root), want_proof);
}

#[test]
fn truncation_and_corruption_are_typed() {
    let root = position(CORE).unwrap();
    let expected = meta(&root, 8, 4, 4, 0);
    let mut search = Dfpn::try_new(
        &root,
        Hand,
        crate::clock::Instant::now() + Duration::from_secs(30),
        (4, 4),
        Noop,
    )
    .unwrap();
    search.enable_resumable(Some(Duration::ZERO));
    assert_eq!(search.solve_or_pause(&root), SolveOutcome::Paused);
    let mut bytes = Vec::new();
    search.write_checkpoint(&expected, 1, &mut bytes).unwrap();

    let fresh = || {
        Dfpn::try_new(
            &root,
            Hand,
            crate::clock::Instant::now() + Duration::from_secs(30),
            (4, 4),
            Noop,
        )
        .unwrap()
    };
    let mut truncated = bytes[..bytes.len() - 17].to_vec();
    let error = fresh()
        .restore_checkpoint(&expected, &mut &truncated[..], truncated.len() as u64)
        .unwrap_err();
    assert!(matches!(error, Error::TailTruncated { .. }), "{error}");

    let mut bad_magic = bytes.clone();
    bad_magic[0] ^= 1;
    let error = fresh()
        .restore_checkpoint(&expected, &mut &bad_magic[..], bad_magic.len() as u64)
        .unwrap_err();
    assert!(matches!(error, Error::BadMagic { .. }), "{error}");

    let mut bad_version = bytes.clone();
    bad_version[8] = 9;
    let error = fresh()
        .restore_checkpoint(&expected, &mut &bad_version[..], bad_version.len() as u64)
        .unwrap_err();
    assert!(matches!(error, Error::Version { version: 9 }), "{error}");

    let mut bad_state = bytes.clone();
    let at = bad_state.len() / 2;
    bad_state[at] ^= 0x55;
    let error = fresh()
        .restore_checkpoint(&expected, &mut &bad_state[..], bad_state.len() as u64)
        .unwrap_err();
    assert!(matches!(error, Error::Checksum { .. }), "{error}");

    let mut wrong = expected.clone();
    wrong.seed = 7;
    let error = fresh()
        .restore_checkpoint(&wrong, &mut &bytes[..], bytes.len() as u64)
        .unwrap_err();
    assert!(
        matches!(error, Error::Mismatch { field: "seed", .. }),
        "{error}"
    );
    let _ = &mut truncated;
}

#[test]
fn every_saved_config_field_mismatches_with_a_name_and_remedy() {
    let root = position(CORE).unwrap();
    let base = meta(&root, 8, 4, 4, 0);
    let cases: Vec<(CheckpointMeta, &str)> = vec![
        (
            CheckpointMeta {
                root_fen: "8/8/8/8/8/8/8/K6k w - - 0 1".into(),
                ..base.clone()
            },
            "root position",
        ),
        (
            CheckpointMeta {
                guide: "none".into(),
                ..base.clone()
            },
            "guide",
        ),
        (
            CheckpointMeta {
                grade: true,
                ..base.clone()
            },
            "grade",
        ),
        (
            CheckpointMeta {
                seed: 3,
                ..base.clone()
            },
            "seed",
        ),
        (
            CheckpointMeta {
                model_digest: "abc".into(),
                ..base.clone()
            },
            "model digest",
        ),
        (
            CheckpointMeta {
                memory_mb: 16,
                ..base.clone()
            },
            "memory",
        ),
        (
            CheckpointMeta {
                proofs_mb: 5,
                ..base.clone()
            },
            "memory split",
        ),
        (
            CheckpointMeta {
                eval_limit: Some(1),
                ..base.clone()
            },
            "eval limit",
        ),
        (
            CheckpointMeta {
                move_limit: Some(2),
                ..base.clone()
            },
            "move limit",
        ),
        (
            CheckpointMeta {
                db_path: Some("x.proofdb".into()),
                ..base.clone()
            },
            "db",
        ),
    ];
    for (current, field) in cases {
        let error = base.check_config(&current).unwrap_err();
        assert!(
            matches!(error, Error::Mismatch { field: got, .. } if got == field),
            "{field}: {error}"
        );
        let text = error.to_string();
        assert!(text.contains(field), "{field}: {text}");
        assert!(
            text.contains("use the same") || text.contains("resume") || text.contains("new"),
            "{text}"
        );
    }
}
