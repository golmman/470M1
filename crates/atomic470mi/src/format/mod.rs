//! The compact proof format of `docs/proof-format.md`, the prover's side: a
//! proof written from the search's moves, and read back for `line`.
//!
//! Adapted from provari `bceb1ee1faf7d9cf2422eb89c931be69ae30619d`
//! (`src/format.rs`): tablebase verdicts removed; a header with
//! `tablebases > 0` cannot be walked here. The move order, LEB128 indices,
//! zstd frame and header fields are unchanged. This tree is plan 6's split of
//! that one file; `mod.rs` keeps the public surface, and each child module
//! keeps its own `Provenance:` line. See `PROVENANCE.md`.

use std::collections::HashMap;

mod decode;
mod encode;
mod error;
mod jsonl;
mod order;
mod source;
mod walk;

pub use decode::{decode, read};
pub use encode::{encode, encode_source, file};
pub use error::Error;
pub use jsonl::encode_jsonl;
#[cfg(test)]
use order::{State, is_capture, judge, number, won_at_once};
pub use source::ProofSource;
pub use walk::{strategy, walk, walk_source};

use crate::board::Move;
use crate::types::Color;

/// The format's version.
const VERSION: u64 = 1;
/// A compact proof's header.
pub struct Header {
    pub root: String,
    /// The side the proof wins for, named only where it is not the side to
    /// move at the root.
    pub attacker: Option<Color>,
    /// The most pieces a tablebase verdict may have, 0 for none.
    pub tablebases: usize,
    /// The proof's length in attacker moves.
    pub moves: u32,
    /// The moves written.
    pub positions: u64,
}

/// The move of every attacker position a proof proves, by hash.
pub type Strategy = HashMap<u64, Option<Move>>;

#[cfg(test)]
pub(crate) mod tests;
