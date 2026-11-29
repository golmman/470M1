//! A proof in JSON lines, as the compact format's bytes.
//!
//! Provenance: adapted from provari `src/format.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use std::collections::HashMap;

use serde_json::Value;

use crate::board::{Move, Position};

use super::{Error, Header, encode};

/// A proof in JSON lines as the bytes of a compact one, its moves taken by
/// position and counter, as the lines list them; JSON lines prove wins for
/// the side to move.
pub fn encode_jsonl(text: &str) -> Result<(Header, Vec<u8>), Error> {
    let parse = |fen: &str| -> Result<Position, Error> {
        crate::position(fen)
            .map_err(|error| Error::Position(format!("an illegal position {fen}: {error}")))
    };
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let head: Value = serde_json::from_str(
        lines
            .next()
            .ok_or_else(|| Error::Json("an empty proof".to_owned()))?,
    )
    .map_err(|e| Error::Json(e.to_string()))?;
    let root = parse(
        head["root"]
            .as_str()
            .ok_or_else(|| Error::Header("a proof without its root".to_owned()))?,
    )?;
    let mut moves = HashMap::new();
    for line in lines {
        let entry: Value = serde_json::from_str(line).map_err(|e| Error::Json(e.to_string()))?;
        let Some(uci) = entry["move"].as_str() else {
            continue;
        };
        let pos = parse(
            entry["fen"]
                .as_str()
                .ok_or_else(|| Error::Header("a line without its position".to_owned()))?,
        )?;
        let m =
            Move::from_uci(&pos, uci).ok_or_else(|| Error::Move(format!("{uci} is not legal")))?;
        moves.insert((pos.hash(), pos.halfmoves()), m);
    }
    let attacker = root.turn();
    encode(&root, attacker, |pos| {
        moves.get(&(pos.hash(), pos.halfmoves())).copied()
    })
}
