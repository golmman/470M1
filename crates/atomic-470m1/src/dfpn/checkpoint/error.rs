//! Typed checkpoint failures: format, checksum, configuration mismatch and
//! I/O, each naming what failed and what to do.

use std::fmt;
use std::io;

/// Why a checkpoint could not be read, validated or written.
#[derive(Debug)]
pub enum Error {
    /// The file is not a checkpoint (bad magic).
    BadMagic { got: [u8; 8] },
    /// The file's format version is not supported.
    Version { version: u16 },
    /// The header's reserved field is nonzero.
    Reserved { reserved: u16 },
    /// The header's fingerprint does not match its metadata section.
    Fingerprint { expected: u64, got: u64 },
    /// A section checksum or the footer checksum does not match.
    Checksum {
        section: &'static str,
        expected: u32,
        got: u32,
    },
    /// The file ends inside its header, a section or the footer (a torn
    /// tail); the app may recover the previous generation.
    TailTruncated { have: u64, need: u64 },
    /// The file is longer or shorter than its header's total length in a way
    /// that is not a plain truncation (a corrupt tail).
    TailCorrupt { have: u64, declared: u64 },
    /// A section or state field is malformed.
    Format { what: &'static str, detail: String },
    /// A saved configuration field differs from the current run's.
    Mismatch {
        field: &'static str,
        saved: String,
        current: String,
        remedy: &'static str,
    },
    /// The proof-database prefix recorded by the checkpoint is missing.
    DbPrefix {
        needed_bytes: u64,
        have_bytes: u64,
        detail: String,
    },
    /// An operating-system read or write failed.
    Io {
        op: &'static str,
        path: Option<String>,
        source: io::Error,
    },
}

impl Error {
    pub(super) fn format(what: &'static str, detail: impl Into<String>) -> Error {
        Error::Format {
            what,
            detail: detail.into(),
        }
    }

    pub(super) fn mismatch(
        field: &'static str,
        saved: impl ToString,
        current: impl ToString,
        remedy: &'static str,
    ) -> Error {
        Error::Mismatch {
            field,
            saved: saved.to_string(),
            current: current.to_string(),
            remedy,
        }
    }

    pub(super) fn io(op: &'static str, source: io::Error) -> Error {
        Error::Io {
            op,
            path: None,
            source,
        }
    }

    /// Whether the failure is a torn or corrupt tail that may fall back to
    /// the previous valid generation.
    pub fn is_tail(&self) -> bool {
        matches!(
            self,
            Error::TailTruncated { .. } | Error::TailCorrupt { .. }
        )
    }
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::BadMagic { got } => write!(
                out,
                "checkpoint bad magic {got:?} at offset 0 (expected 470M1CKP): \
                 pass a checkpoint file written by 470MI or start a new checkpoint"
            ),
            Error::Version { version } => write!(
                out,
                "checkpoint format version {version} at offset 8 (supported: 1): \
                 use a checkpoint from this 470MI or start a new checkpoint"
            ),
            Error::Reserved { reserved } => write!(
                out,
                "checkpoint reserved field {reserved} at offset 10 (must be 0): \
                 the header is corrupt; use the previous checkpoint or start a new one"
            ),
            Error::Fingerprint { expected, got } => write!(
                out,
                "checkpoint config fingerprint 0x{got:016x} does not match the \
                 metadata's 0x{expected:016x}: the checkpoint is corrupt; use the \
                 previous checkpoint or start a new one"
            ),
            Error::Checksum {
                section,
                expected,
                got,
            } => write!(
                out,
                "checkpoint {section} checksum mismatch (expected 0x{expected:08x}, \
                 got 0x{got:08x}): the file is corrupt; use the previous checkpoint \
                 or start a new one"
            ),
            Error::TailTruncated { have, need } => write!(
                out,
                "checkpoint is truncated (have {have} bytes, need {need}): the tail \
                 was torn; restore the previous generation or start a new checkpoint"
            ),
            Error::TailCorrupt { have, declared } => write!(
                out,
                "checkpoint length is {have} bytes, header declares {declared}: the \
                 tail is corrupt; restore the previous generation or start a new one"
            ),
            Error::Format { what, detail } => {
                write!(out, "checkpoint {what}: {detail}")
            }
            Error::Mismatch {
                field,
                saved,
                current,
                remedy,
            } => write!(
                out,
                "checkpoint mismatch on {field}: saved {saved}, current {current}: \
                 {remedy}"
            ),
            Error::DbPrefix {
                needed_bytes,
                have_bytes,
                detail,
            } => write!(
                out,
                "checkpoint database prefix needs {needed_bytes} committed bytes, \
                 found {have_bytes} ({detail}): restore the database or pass the \
                 matching --db path and database"
            ),
            Error::Io { op, path, source } => match path {
                Some(path) => write!(out, "checkpoint {op} {path}: {source}"),
                None => write!(out, "checkpoint {op}: {source}"),
            },
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
