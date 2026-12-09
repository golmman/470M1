//! The pruned SFNNv20 file: its typed reader, header and dense stacks.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`from_bytes`, `read_header`, `read_stack`; `prune` and the varifish
//! format removed); see `PROVENANCE.md`.

use std::borrow::Cow;
use std::fs;
use std::path::Path;

use super::inputs::{BLOCK, BLOCKS, PAIRS, THREATS};
use super::shared::{HALF, INPUTS, Reader};
use super::stacks::{FC0, FC1, LAST, Network, STACKS, Stack};
use super::weights::Weights;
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
        Network::parse(&bytes, |table| Cow::Owned(table.to_vec()))
            .map_err(|reason| Error::network(path, reason))
    }

    /// A network from its file's bytes, which start with `PRUNED`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Network> {
        Network::parse(bytes, |table| Cow::Owned(table.to_vec())).map_err(|reason| Error::Network {
            path: "<network bytes>".into(),
            reason: reason.to_string(),
        })
    }

    /// A network like `from_bytes`, except that its two weight tables are
    /// borrowed from `bytes` rather than copied: for data the binary
    /// embeds.
    pub fn from_static(bytes: &'static [u8]) -> Result<Network> {
        Network::parse(bytes, Cow::Borrowed).map_err(|reason| Error::Network {
            path: "<network bytes>".into(),
            reason: reason.to_string(),
        })
    }

    fn parse<'a>(
        bytes: &'a [u8],
        keep: impl Fn(&'a [i8]) -> Cow<'static, [i8]>,
    ) -> std::result::Result<Network, Reason> {
        let mut file = Reader::new(bytes);
        let header = read_header(&mut file)?;
        let biases = file
            .many(HALF, i16::from_le_bytes)?
            .into_boxed_slice()
            .try_into()
            .map_err(|_| Reason::from("wrong number of biases"))?;
        let threats = keep(as_i8(file.bytes((THREATS + PAIRS) * HALF)?));
        let piece_squares = keep(as_i8(file.bytes(BLOCKS * BLOCK * HALF)?));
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
            threats: Weights::new(threats),
            piece_squares: Weights::new(piece_squares),
            copying: std::sync::atomic::AtomicBool::new(false),
            stacks,
            stored: header.stored,
            scale: header.scale,
        })
    }
}

/// `bytes` read as the `i8` weights they encode, without a copy.
fn as_i8(bytes: &[u8]) -> &[i8] {
    // SAFETY: `i8` and `u8` have the same size and alignment 1, and every
    // bit pattern is a valid `i8`; the slice borrows `bytes` for the same
    // lifetime.
    unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast::<i8>(), bytes.len()) }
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
    use super::{BLOCK, BLOCKS, FC0, FC1, HALF, LAST, Network, PAIRS, PRUNED, STACKS};
    use super::{TABLE_HASH, THREATS, VERSION, stack_hash, transformer_hash};
    use crate::board::Position;

    /// The smallest file `read_header` and `read_stack` accept: one stored
    /// stack every one of the 192 falls back on, with a nonzero pattern of
    /// weights so evaluations read the tables.
    fn synthetic() -> Vec<u8> {
        let mut bytes = Vec::new();
        fn put(bytes: &mut Vec<u8>, value: u32) {
            bytes.extend(value.to_le_bytes());
        }
        put(&mut bytes, PRUNED);
        put(
            &mut bytes,
            transformer_hash(HALF) ^ stack_hash(HALF) ^ TABLE_HASH,
        );
        put(&mut bytes, 0); // the description's length
        bytes.extend(1i32.to_le_bytes()); // scale's numerator
        bytes.extend(1i32.to_le_bytes()); // scale's denominator
        put(&mut bytes, TABLE_HASH);
        put(&mut bytes, STACKS as u32);
        put(&mut bytes, 1); // one stored stack, which every use falls back on
        bytes.extend([0; 2 * STACKS]);
        put(&mut bytes, transformer_hash(HALF));
        for index in 0..HALF {
            bytes.extend(((index % 9) as i16 - 4).to_le_bytes());
        }
        let weights = |index: usize| ((index * 37 + 11) % 7) as i8 - 3;
        for index in 0..(THREATS + PAIRS) * HALF {
            bytes.extend(weights(index).to_le_bytes());
        }
        for index in 0..BLOCKS * BLOCK * HALF {
            bytes.extend(weights(index).to_le_bytes());
        }
        put(&mut bytes, stack_hash(HALF));
        for index in 0..FC0 {
            bytes.extend((index as i32 - 16).to_le_bytes());
        }
        for index in 0..FC0 * HALF {
            bytes.extend(weights(index).to_le_bytes());
        }
        for index in 0..FC1 {
            bytes.extend((index as i32 - 16).to_le_bytes());
        }
        for index in 0..FC1 * 2 * FC0 {
            bytes.extend(weights(index).to_le_bytes());
        }
        bytes.extend(11i32.to_le_bytes());
        for index in 0..LAST {
            bytes.extend(weights(index).to_le_bytes());
        }
        bytes
    }

    /// `from_static` borrows the two weight tables where `from_bytes` copies
    /// them, and both parse to the same network.
    #[test]
    fn the_embedded_tables_are_borrowed_not_copied() {
        let bytes: &'static [u8] = Box::leak(synthetic().into_boxed_slice());
        let borrowed = Network::from_static(bytes).expect("a static network");
        let owned = Network::from_bytes(bytes).expect("an owned network");
        let (first, last) = (
            bytes.as_ptr() as usize,
            bytes.as_ptr() as usize + bytes.len(),
        );
        for (name, table) in [
            ("threats", borrowed.threats.get()),
            ("piece_squares", borrowed.piece_squares.get()),
        ] {
            let start = table.as_ptr() as usize;
            assert!(
                first <= start && start + table.len() <= last,
                "{name}: the table lies outside the file's bytes"
            );
        }
        for (name, table) in [
            ("threats", owned.threats.get()),
            ("piece_squares", owned.piece_squares.get()),
        ] {
            let start = table.as_ptr() as usize;
            assert!(
                !(first <= start && start + table.len() <= last),
                "{name}: an owned table lies inside the file's bytes"
            );
        }
        let fens = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
        ];
        let positions = fens.map(|fen| Position::from_fen(fen).expect("a legal FEN"));
        let evaluate = |network: &Network| {
            positions
                .iter()
                .map(|pos| network.evaluate(pos).expect("an evaluation"))
                .collect::<Vec<_>>()
        };
        let before = evaluate(&borrowed);
        assert!(before.iter().any(|&value| value != 0));

        // `copy_tables` moves the reads to owned memory: same bytes, same
        // evaluations, and a second call leaves the copies in place.
        borrowed.copy_tables();
        assert!(borrowed.tables_copied());
        for (name, table) in [
            ("threats", borrowed.threats.get()),
            ("piece_squares", borrowed.piece_squares.get()),
        ] {
            let start = table.as_ptr() as usize;
            assert!(
                !(first <= start && start + table.len() <= last),
                "{name}: the copy still lies inside the file's bytes"
            );
        }
        let after = evaluate(&borrowed);
        assert_eq!(before, after, "the copy changed an evaluation");
        assert_eq!(before, evaluate(&owned), "the copy differs from owned");
        let pointers = [
            borrowed.threats.get().as_ptr(),
            borrowed.piece_squares.get().as_ptr(),
        ];
        borrowed.copy_tables();
        assert_eq!(
            pointers,
            [
                borrowed.threats.get().as_ptr(),
                borrowed.piece_squares.get().as_ptr()
            ],
            "a second copy_tables moved a table"
        );

        // On an owned network `copy_tables` is a no-op.
        let owned_pointers = [
            owned.threats.get().as_ptr(),
            owned.piece_squares.get().as_ptr(),
        ];
        owned.copy_tables();
        assert!(!owned.tables_copied());
        assert_eq!(
            owned_pointers,
            [
                owned.threats.get().as_ptr(),
                owned.piece_squares.get().as_ptr()
            ],
            "copy_tables moved an owned table"
        );
    }

    /// `from_static` checks the file like `from_bytes`: an early end and
    /// trailing bytes are both errors.
    #[test]
    fn from_static_checks_the_whole_file() {
        let bytes: &'static [u8] = Box::leak(synthetic().into_boxed_slice());
        assert!(Network::from_static(&bytes[..bytes.len() - 1]).is_err());
        let mut longer = bytes.to_vec();
        longer.push(0);
        assert!(Network::from_static(Box::leak(longer.into_boxed_slice())).is_err());
    }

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
