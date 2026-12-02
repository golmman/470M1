//! provari's AVX2 kernels for the first layer, the transform and the dense
//! stacks, each bit-identical to its `*_portable` twin, called only after
//! run-time detection.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs` (`mod
//! avx2`, `change_rows_in_tiles`) and `src/nnue/legacy.rs` (`avx2::list`,
//! `SET_BITS`, `SET_COUNTS`). provari is GPL-3.0-or-later; its evaluation is
//! a translation of varifish's, Stockfish's design: Stockfish, a UCI chess
//! playing engine derived from Glaurung 2.1, Copyright (C) 2004-2026 The
//! Stockfish developers, under the GNU General Public License, version 3 or
//! later. See `PROVENANCE.md`.

mod dense;
mod layer;

pub(in crate::guide::nnue) use dense::{first_layer, later_layers};
pub(in crate::guide::nnue) use layer::{change_rows, list, products};
