//! Proofs in JSON lines: a position and its move on each line.
//!
//! Provenance: adapted from provari `src/check.rs`; split here by plan 7, no
//! code re-copied. See `PROVENANCE.md`.
use std::time::Instant;

use serde_json::Value;
use shakmaty::{Position, uci::UciMove};

use crate::checker::Checker;
use crate::error::Rejection;
use crate::rules::parse;
use crate::run::Shown;

/// Checks a proof: how many attacker positions it wins, its length, and the
/// root's own counter, as its moves are given by position and counter.
pub(crate) fn check(text: &str, deadline: Option<Instant>) -> Result<Shown, Rejection> {
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let header: Value = serde_json::from_str(
        lines
            .next()
            .ok_or_else(|| Rejection::invalid("an empty proof"))?,
    )
    .map_err(|error| Rejection::invalid(format!("a bad header: {error}")))?;
    let root = parse(
        header["root"]
            .as_str()
            .ok_or_else(|| Rejection::invalid("no root"))?,
    )?;
    let mut checker = Checker::new(root.turn(), deadline);
    for line in lines {
        let entry: Value = serde_json::from_str(line)
            .map_err(|error| Rejection::invalid(format!("a bad line: {error}")))?;
        let Some(uci) = entry["move"].as_str() else {
            continue;
        };
        let pos = parse(
            entry["fen"]
                .as_str()
                .ok_or_else(|| Rejection::invalid("a line without a position"))?,
        )?;
        let m: UciMove = uci
            .parse()
            .map_err(|_| Rejection::invalid(format!("a bad move {uci}")))?;
        let id = checker.id(&pos);
        checker.moves.insert((id, pos.halfmoves()), m);
    }
    let id = checker.id(&root);
    if !checker.ends(&root)? {
        checker.attacker_to_move(&root, id)?;
    }
    checker.check_repetitions()?;
    Ok((checker.won.len(), header["moves"].clone(), root.halfmoves()))
}
