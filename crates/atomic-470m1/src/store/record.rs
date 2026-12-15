//! The fixed 20-byte proofdb v1 record codec: one full-key proof fact with
//! its version, reserved field and CRC-32C.

use std::path::Path;

use super::crc::crc32c;
use super::error::Error;
use super::{ANY, Fact, MAX_LENGTH, MAX_LIMIT};
use crate::board::Move;

/// Bytes in one record.
pub(super) const RECORD_LEN: usize = 20;
/// The only record version this codec reads and writes.
pub(super) const RECORD_VERSION: u8 = 1;

/// The proof bits of a fact's move, zero for no move.
pub(super) fn move_bits(fact: &Fact) -> u16 {
    fact.m.map_or(0, Move::proof_bits)
}

/// Whether `bits` is a proof move the wire form can carry: kind 0..=6 and a
/// real origin and destination. Zero is handled separately as "no move".
fn valid_move_bits(bits: u16) -> bool {
    let from = bits & 63;
    let to = (bits >> 6) & 63;
    bits >> 12 <= 6 && from != to
}

fn move_fault(bits: u16) -> bool {
    bits == 0 || !valid_move_bits(bits)
}

/// Checks a fact before it is added or encoded.
pub(super) fn validate_fact(key: u64, fact: &Fact, path: &Path) -> Result<(), Error> {
    if fact.length > MAX_LENGTH {
        return Err(Error::InvalidInputLength {
            path: path.to_path_buf(),
            key,
            length: fact.length,
        });
    }
    if fact.limit != ANY && fact.limit > MAX_LIMIT {
        return Err(Error::InvalidInputLimit {
            path: path.to_path_buf(),
            key,
            limit: fact.limit,
        });
    }
    let bits = move_bits(fact);
    if fact.m.is_some() && move_fault(bits) {
        return Err(Error::InvalidInputMove {
            path: path.to_path_buf(),
            key,
            bits,
        });
    }
    Ok(())
}

/// Encodes one fact as the exact 20-byte v1 record.
pub(super) fn encode(key: u64, fact: &Fact, path: &Path) -> Result<[u8; RECORD_LEN], Error> {
    validate_fact(key, fact, path)?;
    let move_bits = move_bits(fact);
    let limit = if fact.limit == ANY {
        255u8
    } else {
        fact.limit as u8
    };
    // Validation above bounds length to 10 bits and limit to 99 or ANY.
    let mut out = [0u8; RECORD_LEN];
    out[0..8].copy_from_slice(&key.to_le_bytes());
    out[8..10].copy_from_slice(&move_bits.to_le_bytes());
    out[10..12].copy_from_slice(&(fact.length as u16).to_le_bytes());
    out[12] = limit;
    out[13] = RECORD_VERSION;
    out[14..16].copy_from_slice(&0u16.to_le_bytes());
    let checksum = crc32c(&out[..16]);
    out[16..20].copy_from_slice(&checksum.to_le_bytes());
    Ok(out)
}

/// Decodes one 20-byte record, checking its checksum before its fields.
pub(super) fn decode(
    bytes: &[u8; RECORD_LEN],
    path: &Path,
    offset: u64,
) -> Result<(u64, Fact), Error> {
    let stored = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let calculated = crc32c(&bytes[..16]);
    if stored != calculated {
        return Err(Error::RecordChecksum {
            path: path.to_path_buf(),
            offset,
            expected: calculated,
            got: stored,
        });
    }
    let version = bytes[13];
    if version != RECORD_VERSION {
        return Err(Error::UnsupportedRecordVersion {
            path: path.to_path_buf(),
            offset,
            version,
        });
    }
    let reserved = u16::from_le_bytes([bytes[14], bytes[15]]);
    if reserved != 0 {
        return Err(Error::InvalidRecordReserved {
            path: path.to_path_buf(),
            offset,
            reserved,
        });
    }
    let move_bits = u16::from_le_bytes([bytes[8], bytes[9]]);
    let m = if move_bits == 0 {
        None
    } else if !valid_move_bits(move_bits) {
        return Err(Error::InvalidRecordMove {
            path: path.to_path_buf(),
            offset,
            bits: move_bits,
        });
    } else {
        Some(Move::from_proof_bits(move_bits))
    };
    let length = u16::from_le_bytes([bytes[10], bytes[11]]);
    if u32::from(length) > MAX_LENGTH {
        return Err(Error::InvalidRecordLength {
            path: path.to_path_buf(),
            offset,
            length,
        });
    }
    let limit_byte = bytes[12];
    let limit = match limit_byte {
        0..=99 => u32::from(limit_byte),
        255 => ANY,
        limit => {
            return Err(Error::InvalidRecordLimit {
                path: path.to_path_buf(),
                offset,
                limit,
            });
        }
    };
    let key = u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ]);
    Ok((
        key,
        Fact {
            m,
            length: u32::from(length),
            limit,
        },
    ))
}
