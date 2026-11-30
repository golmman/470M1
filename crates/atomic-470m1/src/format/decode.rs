//! Reading a proof: its file's bytes into a header and indices.
//!
//! Provenance: adapted from provari `src/format.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::types;

use super::{Error, Header, VERSION};

/// A proof in this format: its header and moves; none for a proof in JSON
/// lines.
pub fn read(path: &Path) -> Result<Option<(Header, Vec<u32>)>, Error> {
    let bytes = fs::read(path).map_err(|source| Error::Read {
        path: path.to_owned(),
        source,
    })?;
    decode(&bytes)
}

/// A proof's header and moves from the bytes of its file; none for JSON
/// lines.
pub fn decode(bytes: &[u8]) -> Result<Option<(Header, Vec<u32>)>, Error> {
    let Some(end) = bytes.iter().take(4096).position(|&byte| byte == b'\n') else {
        return Ok(None);
    };
    let Ok(head) = serde_json::from_slice::<Value>(&bytes[..end]) else {
        return Ok(None);
    };
    if head.get("provari").is_none() {
        return Ok(None);
    }
    if head["provari"] != VERSION || head["variant"] != "atomic" {
        return Err(Error::Header(format!(
            "not a proof this version reads: {head}"
        )));
    }
    let number = |key: &str| {
        head[key]
            .as_u64()
            .ok_or_else(|| Error::Header(format!("a bad {key}")))
    };
    let attacker = head
        .get("attacker")
        .map(|attacker| {
            attacker
                .as_str()
                .and_then(types::parse_color)
                .ok_or_else(|| Error::Header("a bad attacker".to_owned()))
        })
        .transpose()?;
    let header = Header {
        root: head["root"]
            .as_str()
            .ok_or_else(|| Error::Header("a bad root".to_owned()))?
            .to_owned(),
        attacker,
        tablebases: number("tablebases")? as usize,
        moves: number("moves")? as u32,
        positions: number("positions")?,
    };
    let body = zstd::bulk::decompress(&bytes[end + 1..], header.positions as usize * 2 + 1)
        .map_err(|e| Error::Zstd(format!("a damaged proof: {e}")))?;
    let mut indices = Vec::with_capacity(header.positions as usize);
    let mut body = body.iter();
    while let Some(&first) = body.next() {
        if first < 128 {
            indices.push(u32::from(first));
        } else {
            let second = *body
                .next()
                .ok_or_else(|| Error::Zstd("a damaged proof: a move cut short".to_owned()))?;
            indices.push(u32::from(first & 127) | u32::from(second) << 7);
        }
    }
    if indices.len() as u64 != header.positions {
        return Err(Error::Mismatch(
            "a damaged proof: the moves do not match the header".to_owned(),
        ));
    }
    Ok(Some((header, indices)))
}
