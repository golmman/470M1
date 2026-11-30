//! The compact proof: its header, moves, walk, and move numbers.
//!
//! Provenance: adapted from provari `src/check.rs`; split here by plan 7, no
//! code re-copied. See `PROVENANCE.md`.
use std::io::Read;
use std::time::Instant;

use serde_json::{Value, json};
use shakmaty::{Color, Move, Position, uci::UciMove};

use crate::checker::cycle;
use crate::error::Rejection;
use crate::limits::{MOST_HEADER, MOST_POSITIONS};
use crate::rules::parse;
use crate::run::Shown;
use crate::walk::Walker;
use crate::{FIELDS, VERSION};

/// The header of a proof in the compact format, its first line, and the rest
/// of the file; none for JSON lines, whose header has no `provari` field.
pub(crate) fn compact_header(bytes: &[u8]) -> Option<(Value, &[u8])> {
    let end = bytes
        .iter()
        .take(MOST_HEADER)
        .position(|&byte| byte == b'\n')?;
    let header: Value = serde_json::from_slice(&bytes[..end]).ok()?;
    header.get("provari")?;
    Some((header, &bytes[end + 1..]))
}

/// Checks a proof in the compact format: how many attacker positions it
/// proves, its length, and the counter up to which its root may go.
pub(crate) fn check_compact(
    header: &Value,
    body: &[u8],
    deadline: Option<Instant>,
) -> Result<Shown, Rejection> {
    let fields = header
        .as_object()
        .ok_or_else(|| Rejection::invalid("a bad header"))?;
    let named = usize::from(fields.contains_key("attacker"));
    if fields.len() != FIELDS.len() + named || !FIELDS.iter().all(|key| fields.contains_key(*key)) {
        return Err(Rejection::invalid(format!(
            "the header's fields must be {}, and attacker where the side to move is not",
            FIELDS.join(", ")
        )));
    }
    let number = |key: &str| {
        fields[key]
            .as_u64()
            .ok_or_else(|| Rejection::invalid(format!("a bad {key} in the header")))
    };
    if number("provari")? != VERSION {
        return Err(Rejection::invalid(format!(
            "format version {} is not known",
            fields["provari"]
        )));
    }
    if fields["variant"] != "atomic" {
        return Err(Rejection::invalid(format!(
            "variant {} is not known",
            fields["variant"]
        )));
    }
    let root = parse(
        fields["root"]
            .as_str()
            .ok_or_else(|| Rejection::invalid("a bad root in the header"))?,
    )?;
    // The side to move attacks, unless the header names the other side.
    let attacker = match fields.get("attacker") {
        None => root.turn(),
        Some(named) => match named.as_str().map(|name| name.parse::<Color>()) {
            Some(Ok(attacker)) if attacker != root.turn() => attacker,
            Some(Ok(_)) => {
                return Err(Rejection::invalid(
                    "the header names the side to move as the attacker",
                ));
            }
            _ => {
                return Err(Rejection::invalid(format!(
                    "a bad attacker in the header: {named}"
                )));
            }
        },
    };
    let (pieces, claimed, positions) = (
        number("tablebases")?,
        number("moves")?,
        number("positions")?,
    );
    if positions > MOST_POSITIONS {
        return Err(Rejection::unchecked(format!(
            "cannot check: more than {MOST_POSITIONS} moves written"
        )));
    }
    if pieces > 0 {
        return Err(Rejection::unchecked(format!(
            "cannot check: needs the tablebases up to {pieces} pieces"
        )));
    }
    let moves = read_moves(body, positions)?;
    let mut walker = Walker::new(attacker, &moves, deadline);
    let (length, counter) = walker.root(&root)?;
    if walker.next != moves.len() {
        return Err(Rejection::invalid(format!(
            "{} of the proof's moves are left over",
            moves.len() - walker.next
        )));
    }
    cycle(&walker.places, &walker.edges)?;
    if u64::from(length) != claimed {
        return Err(Rejection::invalid(format!(
            "the proof takes {length} moves, not {claimed}"
        )));
    }
    Ok((walker.won, json!(length), counter))
}

/// The moves of a compact proof: one zstd frame holding exactly `positions`
/// LEB128 numbers, each in one or two bytes, as no position has 16,384 legal
/// moves. The frame is read only as far as that many moves could reach, so
/// that memory follows the data, not the header's claim.
pub(crate) fn read_moves(body: &[u8], positions: u64) -> Result<Vec<u32>, Rejection> {
    let frame = zstd::zstd_safe::find_frame_compressed_size(body)
        .map_err(|_| Rejection::invalid("a damaged zstd frame"))?;
    if frame != body.len() {
        return Err(Rejection::invalid("data after the zstd frame"));
    }
    let most = positions * 2;
    let mut bytes = Vec::new();
    zstd::stream::read::Decoder::with_buffer(body)
        .map_err(|error| Rejection::invalid(format!("a damaged zstd frame: {error}")))?
        .single_frame()
        .take(most + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| Rejection::invalid(format!("a damaged zstd frame: {error}")))?;
    if bytes.len() as u64 > most {
        return Err(Rejection::invalid(format!(
            "more moves than the header's {positions}"
        )));
    }
    let mut moves = Vec::with_capacity(bytes.len());
    let mut bytes = bytes.iter();
    while let Some(&first) = bytes.next() {
        let value = if first < 128 {
            u32::from(first)
        } else {
            match bytes.next() {
                Some(&second) if second != 0 && second < 128 => {
                    u32::from(first & 127) | u32::from(second) << 7
                }
                Some(_) => {
                    return Err(Rejection::invalid(
                        "a move not in its shortest form, or too large",
                    ));
                }
                None => return Err(Rejection::invalid("the last move is cut short")),
            }
        };
        moves.push(value);
    }
    if moves.len() as u64 != positions {
        return Err(Rejection::invalid(format!(
            "{} moves where the header says {positions}",
            moves.len()
        )));
    }
    Ok(moves)
}

/// A move's number in the format's order: the square it leaves, the square it
/// reaches (the king's, castling), its promotion.
pub(crate) fn number(m: Move) -> u32 {
    match UciMove::from_standard(m) {
        UciMove::Normal {
            from,
            to,
            promotion,
        } => {
            let promotion = match promotion {
                None => 0,
                Some(shakmaty::Role::Knight) => 1,
                Some(shakmaty::Role::Bishop) => 2,
                Some(shakmaty::Role::Rook) => 3,
                Some(_) => 4,
            };
            (from.to_u32() * 64 + to.to_u32()) * 5 + promotion
        }
        _ => {
            let kind = match UciMove::from_standard(m) {
                UciMove::Normal { .. } => Some(0),
                _ => None,
            };
            kind.expect("invariant: Atomic has no drops or null moves")
        }
    }
}
