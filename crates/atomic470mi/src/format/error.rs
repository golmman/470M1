//! Why a proof cannot be written or read.
//!
//! Provenance: adapted from provari `src/format.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum Error {
    /// A proof file could not be read.
    Read { path: PathBuf, source: io::Error },
    /// JSON is malformed, or a needed field is missing.
    Json(String),
    /// A zstd frame is damaged, or cannot be written.
    Zstd(String),
    /// The header is not one this format knows.
    Header(String),
    /// A position in the proof is not one a game reaches.
    Position(String),
    /// A move in the proof is not legal where it is played.
    Move(String),
    /// A proof walk failed.
    Walk(String),
    /// The proof needs tablebases, which cannot be walked here.
    Tablebases(String),
    /// The proof does not match its own header or file.
    Mismatch(String),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Read { path, source } => write!(out, "{}: {source}", path.display()),
            Error::Json(message)
            | Error::Zstd(message)
            | Error::Header(message)
            | Error::Position(message)
            | Error::Move(message)
            | Error::Walk(message)
            | Error::Tablebases(message)
            | Error::Mismatch(message) => write!(out, "{message}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Read { source, .. } => Some(source),
            _ => None,
        }
    }
}
