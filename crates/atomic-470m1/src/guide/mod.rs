//! The learned guide: provari's provability model and the pruned SFNNv20
//! network its first layer is read from.
//!
//! The network is a local input, as the tablebases are, and is loaded once at
//! the edge; the search keeps it behind the `Guide` seam. Only the pruned
//! `PRV2` format is read. The implementation is portable, with provari's
//! AVX2 kernels on x86_64 behind run-time detection, and is bit-exact with
//! the pinned upstream.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/model.rs`,
//! `src/nnue/mod.rs`, `src/nnue/sfnnv20.rs` and fragments of
//! `src/nnue/legacy.rs`; see `PROVENANCE.md`.

use std::fmt;

mod model;
mod nnue;
pub(crate) mod state;

pub use model::{FEATURES, Model, NAMES};
pub use nnue::{Accumulator, Network, RefreshCache, Transformed};

/// A learned-guide result.
pub type Result<T> = std::result::Result<T, Error>;

/// A file's reason for failing, before the loader adds the path.
#[derive(Debug)]
pub(crate) struct Reason(pub(crate) String);

impl From<&str> for Reason {
    fn from(reason: &str) -> Reason {
        Reason(reason.to_owned())
    }
}

impl From<String> for Reason {
    fn from(reason: String) -> Reason {
        Reason(reason)
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        out.write_str(&self.0)
    }
}

impl std::error::Error for Reason {}

/// Why a learned guide could not be loaded or used.
#[derive(Debug)]
pub enum Error {
    /// The model file failed to read or parse.
    Model { path: String, reason: String },
    /// The network file failed to read or parse.
    Network { path: String, reason: String },
    /// An accumulator of one network was handed to another.
    Mixed,
    /// A guide state saved in a checkpoint could not be restored.
    State(String),
}

impl Error {
    pub(crate) fn model(path: &std::path::Path, reason: impl ToString) -> Error {
        Error::Model {
            path: path.display().to_string(),
            reason: reason.to_string(),
        }
    }

    pub(crate) fn network(path: &std::path::Path, reason: impl ToString) -> Error {
        Error::Network {
            path: path.display().to_string(),
            reason: reason.to_string(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Model { path, reason } => {
                write!(
                    out,
                    "the model {path}: {reason}; fetch it with data/fetch.sh"
                )
            }
            Error::Network { path, reason } => {
                write!(
                    out,
                    "the network {path}: {reason}; fetch it with data/fetch.sh"
                )
            }
            Error::Mixed => out.write_str(
                "a first layer of another network was used; load one network per search",
            ),
            Error::State(reason) => write!(out, "the guide checkpoint state: {reason}"),
        }
    }
}

impl std::error::Error for Error {}
