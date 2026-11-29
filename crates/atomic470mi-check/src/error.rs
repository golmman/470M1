//! The checker's typed failures: an entry error and a proof's rejection.
//!
//! Provenance: adapted from provari `src/check.rs`; split here by plan 7, no
//! code re-copied. See `PROVENANCE.md`.
use std::fmt;

/// Why a check cannot start or finish: the command's entry failed.
#[derive(Debug)]
pub enum Error {
    /// The options are out of range, or no proof was given.
    Options(String),
    /// A checking thread could not start or stopped.
    Thread(String),
    /// A proof was not checked.
    Incomplete,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Options(message) | Error::Thread(message) => write!(out, "{message}"),
            Error::Incomplete => write!(out, "a proof was not checked"),
        }
    }
}

impl std::error::Error for Error {}

/// Why one proof is invalid, or cannot be checked.
#[derive(Debug, PartialEq, Eq)]
pub enum Rejection {
    /// The proof is wrong.
    Invalid(String),
    /// The checker cannot decide: beyond its limits or tablebases.
    Unchecked(String),
}

impl Rejection {
    pub(crate) fn invalid(message: impl Into<String>) -> Rejection {
        Rejection::Invalid(message.into())
    }

    pub(crate) fn unchecked(message: impl Into<String>) -> Rejection {
        Rejection::Unchecked(message.into())
    }
}

impl fmt::Display for Rejection {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Rejection::Invalid(message) | Rejection::Unchecked(message) => write!(out, "{message}"),
        }
    }
}

impl std::error::Error for Rejection {}
