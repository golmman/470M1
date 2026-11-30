//! Checks win proofs without the prover's code: the rules come from shakmaty
//! alone. Tablebase verdicts are not supported; a compact proof whose header
//! asks for them is `valid: null` (unchecked).
//!
//! Adapted from provari `bceb1ee1faf7d9cf2422eb89c931be69ae30619d`
//! (`src/check.rs`): shakmaty-syzygy and all tablebase code removed. Plan 7
//! moved the checker into this crate and split the file; no code was
//! re-copied. See `PROVENANCE.md`.
//!
//! This crate shares no code with the prover, in either direction, so that a
//! mistake in the prover's board, search or proofs cannot also hide in the
//! check. It depends only on shakmaty, serde_json and zstd; the independence
//! test reads this crate's source and manifest to keep it that way. Only its
//! entry points are visible outside it, `check_paths` and `check_proof`, so
//! the app can run the checker but not borrow its parts. Keep it that way: a
//! helper both sides need is written twice.
//!
//! Proofs come in the compact format of `docs/proof-format.md`, walked as it
//! describes (`Walker`), or in JSON lines, with a position and its move a line
//! (`Checker`). Either way, from the root the attacker, the side to move
//! unless a compact header names the other side, plays the proof's move in
//! each of its positions and every legal defence is followed. Every line must
//! end in a win: the defender's king exploded or mated. The 50-move limit, a
//! draw, or any other position the proof has no move for makes the proof
//! invalid, and so does any line that can repeat a position: the positions the
//! proof reaches, without their 50-move counters, must never lead back to one
//! another. JSON lines leave out the positions where a capture wins at once;
//! the compact format also those it settles by a mate or a check that wins in
//! two.
//!
//! `470MI check PROOF... [--workers N] [--seconds S] [--compact-only]` maps
//! to `check_paths`, which returns a JSON line for each proof, in order.
//! A valid proof's line gives the attacker
//! positions it proves, its length and the 50-move counter up to which its
//! root may go, worked out as `docs/proof-format.md` describes (for JSON lines,
//! the root's own). `valid` is false for a proof found wrong, and null for one
//! cannot check: a proof that needs tablebases, or one beyond its limits
//! (`MOST_BYTES` a file, `MOST_POSITIONS` moves written, `MOST_PLACES`
//! positions walked, `MOST_DEPTH` attacker moves deep, S seconds a proof).
//! With `--compact-only` it refuses JSON lines, which a server need not read.

mod checker;
mod compact;
mod error;
mod jsonl;
mod limits;
mod rules;
mod run;
mod walk;

#[cfg(test)]
pub(crate) use checker::Checker;
pub use error::{Error, Rejection};
#[cfg(test)]
pub(crate) use jsonl::check;
#[cfg(test)]
pub(crate) use limits::Limits;
#[cfg(test)]
pub(crate) use rules::parse;
#[cfg(test)]
pub(crate) use run::check_bytes;

/// The compact format's version.
pub(crate) const VERSION: u64 = 1;
/// The compact header's fields, all required, and `attacker` besides where
/// the side to move is not the attacker.
pub(crate) const FIELDS: [&str; 6] = [
    "provari",
    "variant",
    "root",
    "tablebases",
    "moves",
    "positions",
];
pub use run::{CheckOptions, check_paths, check_proof};

#[cfg(test)]
mod tests;
