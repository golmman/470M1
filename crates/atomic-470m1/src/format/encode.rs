//! Writing a proof: the public entry points, the file's header line and its
//! zstd frame.
//!
//! Provenance: adapted from provari `src/format.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use serde_json::json;

use crate::board::{Move, Position};
use crate::types::{self, Color};

use super::source::{Closure, ProofSource};
use super::walk::walk_source;
use super::{Error, Header, VERSION};

/// The zstd level proofs are written at: smaller than the fast levels, and
/// still quick.
const LEVEL: i32 = 19;

/// A proof of `root` as the bytes of its file, and its header.
pub fn encode(
    root: &Position,
    attacker: Color,
    source: impl FnMut(&Position) -> Option<Move>,
) -> Result<(Header, Vec<u8>), Error> {
    encode_source(root, attacker, Closure(source))
}

/// `encode` for any proof source: a proof table, a closure's, or a store's.
pub fn encode_source(
    root: &Position,
    attacker: Color,
    source: impl ProofSource,
) -> Result<(Header, Vec<u8>), Error> {
    let (header, indices) = walk_source(root, attacker, source)?;
    let bytes = file(&header, &indices)?;
    Ok((header, bytes))
}

/// A proof's file: its header line, then its moves in a zstd frame.
pub fn file(header: &Header, indices: &[u32]) -> Result<Vec<u8>, Error> {
    let mut body = Vec::with_capacity(indices.len());
    for &index in indices {
        if index < 128 {
            body.push(index as u8);
        } else {
            body.push((index & 127) as u8 | 128);
            body.push((index >> 7) as u8);
        }
    }
    // With zstd's checksum, so that a damaged file shows as damaged.
    let body = zstd::bulk::Compressor::new(LEVEL)
        .and_then(|mut compressor| {
            compressor.include_checksum(true)?;
            compressor.compress(&body)
        })
        .map_err(|e| Error::Zstd(format!("cannot compress: {e}")))?;
    let mut bytes = header_line(header).into_bytes();
    bytes.push(b'\n');
    bytes.extend(body);
    Ok(bytes)
}

/// The header line, `provari` first so that a file shows what it is, and the
/// attacker only where it is not the side to move.
fn header_line(header: &Header) -> String {
    let attacker = header.attacker.map_or(String::new(), |attacker| {
        format!(r#","attacker":"{}""#, types::color_name(attacker))
    });
    format!(
        r#"{{"provari":{VERSION},"variant":"atomic","root":{}{attacker},"tablebases":{},"moves":{},"positions":{}}}"#,
        json!(header.root),
        header.tablebases,
        header.moves,
        header.positions
    )
}
