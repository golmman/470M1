//! The pruned SFNNv20 file: its typed reader, header and dense stacks.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`from_bytes`, `read_header`, `read_stack`; `prune` and the varifish
//! format removed); see `PROVENANCE.md`.

use std::fs;
use std::path::Path;

use super::inputs::{BLOCK, BLOCKS, PAIRS, THREATS};
use super::shared::Reader;
use super::shared::{HALF, INPUTS};
use super::stacks::{FC0, FC1, LAST, Network, STACKS, Stack};
use crate::guide::{Error, Reason, Result};

impl From<super::shared::Early> for Reason {
    fn from(error: super::shared::Early) -> Reason {
        Reason(error.to_string())
    }
}

/// The version varifish's files start with.
const VERSION: u32 = 0x6A44_8AFA;
/// The version provari's pruned files start with: "PRV2" read backwards.
pub(super) const PRUNED: u32 = 0x5052_5632;
/// What sets the inputs of Atomic's networks apart from chess's: "Atom".
const ATOMIC_HASH: u32 = 0x4174_6F6D;
const TABLE_HASH: u32 = 0x5A7A_B1E5;

/// The hash of the inputs: FullThreats', PP_3Wide's and K32H3's, for a
/// first layer of `half` values a side.
const fn transformer_hash(half: usize) -> u32 {
    let mut hash = 0x2C41_EAEAu32;
    hash = hash.rotate_left(1) ^ 0x5C80_FA69;
    hash = hash.rotate_left(1) ^ 0xAB00_5CEF;
    hash ^ ATOMIC_HASH ^ (2 * half as u32)
}

/// The hash the layer stacks' architecture writes into the file, for a
/// first layer of `half` values a side.
const fn stack_hash(half: usize) -> u32 {
    const fn affine(previous: u32, outputs: u32) -> u32 {
        (0xCC03_DAE4u32.wrapping_add(outputs) ^ (previous >> 1)) ^ (previous << 31)
    }
    const fn relu(previous: u32) -> u32 {
        0x538D_24C7u32.wrapping_add(previous)
    }
    let hash = 0xEC42_E90Du32 ^ (2 * half as u32);
    let hash = relu(affine(hash, FC0 as u32));
    let hash = relu(affine(hash, FC1 as u32));
    affine(hash, 1)
}

impl Network {
    pub fn load(path: &Path) -> Result<Network> {
        let bytes = fs::read(path).map_err(|error| Error::network(path, error))?;
        Network::parse(&bytes).map_err(|reason| Error::network(path, reason))
    }

    /// A network from its file's bytes, which start with `PRUNED`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Network> {
        Network::parse(bytes).map_err(|reason| Error::Network {
            path: "<network bytes>".into(),
            reason: reason.to_string(),
        })
    }

    fn parse(bytes: &[u8]) -> std::result::Result<Network, Reason> {
        let mut file = Reader::new(bytes);
        let header = read_header(&mut file)?;
        let biases = file
            .many(HALF, i16::from_le_bytes)?
            .into_boxed_slice()
            .try_into()
            .map_err(|_| Reason::from("wrong number of biases"))?;
        let threats = file.many((THREATS + PAIRS) * HALF, i8::from_le_bytes)?;
        let piece_squares = file.many(BLOCKS * BLOCK * HALF, i8::from_le_bytes)?;
        let mut stacks = Vec::with_capacity(header.count);
        for _ in 0..header.count {
            let layers = read_stack(&mut file)?;
            // The file has each output's weights in a row, the side to
            // move's HALF / 2 then the other's; the dense layer reads them
            // at the first HALF / 2 places of each side's 512, by chunk of
            // four inputs: for each, the four weights of every output in
            // turn.
            let mut w0 = vec![0; FC0 * INPUTS];
            for (index, &weight) in layers.w0.iter().enumerate() {
                let (output, input) = (index / HALF, index % HALF);
                let input = input / (HALF / 2) * (INPUTS / 2) + input % (HALF / 2);
                w0[(input / 4 * FC0 + output) * 4 + input % 4] = weight;
            }
            stacks.push(Stack { w0, ..layers });
        }
        if !file.is_empty() {
            return Err(Reason::from("the network file has trailing bytes"));
        }
        Ok(Network {
            biases,
            threats,
            piece_squares,
            stacks,
            stored: header.stored,
            scale: header.scale,
        })
    }
}

/// What a network file says before its first layer.
struct Header {
    /// The layer stacks it stores, and which of them each of the 192 uses.
    count: usize,
    stored: [u16; STACKS],
    /// A pruned file's factor to run3b's units.
    scale: (i64, i64),
}

/// Reads a file's header up to its first layer's biases.
fn read_header(file: &mut Reader) -> std::result::Result<Header, Reason> {
    let found = file.u32()?;
    let hash = file.u32()?;
    let length = file.u32()? as usize;
    if found != PRUNED || hash != transformer_hash(HALF) ^ stack_hash(HALF) ^ TABLE_HASH {
        return Err(Reason::from(if found == VERSION {
            "a network of varifish's: load the pruned PRV2 file from provari's release"
        } else {
            "not an SFNNv20 Atomic network pruned for provari"
        }));
    }
    file.skip(length)?;
    let (numerator, denominator) = (file.i32()?, file.i32()?);
    if denominator <= 0 {
        return Err(Reason::from("an unexpected factor to run3b's units"));
    }
    let scale = (i64::from(numerator), i64::from(denominator));
    // The table of layer stacks: how many the file stores, and for each of
    // the 192 the stored one it uses, which uses itself.
    if file.u32()? != TABLE_HASH || file.u32()? as usize != STACKS {
        return Err(Reason::from("an unexpected table of layer stacks"));
    }
    let count = file.u32()? as usize;
    let fallbacks = file.many(STACKS, u16::from_le_bytes)?;
    let mut stored = [0; STACKS];
    let mut found = 0;
    for (stack, &fallback) in fallbacks.iter().enumerate() {
        if usize::from(fallback) == stack {
            stored[stack] = found;
            found += 1;
        }
    }
    if count == 0 || usize::from(found) != count {
        return Err(Reason::from("an unexpected table of layer stacks"));
    }
    for (stack, &fallback) in fallbacks.iter().enumerate() {
        let fallback = usize::from(fallback);
        if fallbacks.get(fallback).map(|&own| usize::from(own)) != Some(fallback) {
            return Err(Reason::from("an unexpected table of layer stacks"));
        }
        stored[stack] = stored[fallback];
    }
    if file.u32()? != transformer_hash(HALF) {
        return Err(Reason::from("an unexpected feature transformer"));
    }
    Ok(Header {
        count,
        stored,
        scale,
    })
}

/// Reads a layer stack of a first layer of `half` values a side, its first
/// dense layer's weights as the file has them, a row of `half` an output.
fn read_stack(file: &mut Reader) -> std::result::Result<Stack, Reason> {
    if file.u32()? != stack_hash(HALF) {
        return Err(Reason::from("unexpected dense layers"));
    }
    let mut b0 = [0; FC0];
    for bias in &mut b0 {
        *bias = file.i32()?;
    }
    let w0 = file.many(FC0 * HALF, i8::from_le_bytes)?;
    let mut b1 = [0; FC1];
    for bias in &mut b1 {
        *bias = file.i32()?;
    }
    let w1 = file.many(FC1 * 2 * FC0, i8::from_le_bytes)?;
    let b2 = file.i32()?;
    let mut w2 = [0; LAST];
    for weight in &mut w2 {
        *weight = file.i8()?;
    }
    Ok(Stack {
        b0,
        w0,
        b1,
        w1,
        b2,
        w2,
    })
}

#[cfg(test)]
mod tests {
    use super::{Network, VERSION};

    /// A wrong format version is a typed error that names the remedy.
    #[test]
    fn a_wrong_version_is_a_typed_error() {
        let mut bytes = VERSION.to_le_bytes().to_vec();
        bytes.extend([0; 8]);
        let error = Network::from_bytes(&bytes)
            .err()
            .expect("a varifish header");
        let text = error.to_string();
        assert!(text.contains("varifish"), "{text}");
        assert!(text.contains("PRV2"), "{text}");
    }
}
