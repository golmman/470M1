//! Typed failures of the proof database: what failed, at which byte offset,
//! why, and what to do about it.

use std::fmt;
use std::io;
use std::path::PathBuf;

/// The operation that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IoOp {
    Read,
    Create,
    Open,
    Truncate,
    Write,
    Sync,
    CreateTemp,
    WriteTemp,
    SyncTemp,
    Rename,
    SyncDir,
}

impl fmt::Display for IoOp {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        out.write_str(match self {
            IoOp::Read => "read",
            IoOp::Create => "create",
            IoOp::Open => "open",
            IoOp::Truncate => "truncate",
            IoOp::Write => "write",
            IoOp::Sync => "sync",
            IoOp::CreateTemp => "create temporary file",
            IoOp::WriteTemp => "write temporary file",
            IoOp::SyncTemp => "sync temporary file",
            IoOp::Rename => "rename temporary file",
            IoOp::SyncDir => "sync directory",
        })
    }
}

/// Every way accessing a proof database fails.
#[derive(Debug)]
pub enum Error {
    /// An operating-system I/O failure.
    Io {
        path: PathBuf,
        offset: u64,
        op: IoOp,
        source: io::Error,
    },
    /// A path has no file name for a temporary name.
    InvalidPath { path: PathBuf },
    /// A file shorter than the 12-byte header.
    TruncatedHeader { path: PathBuf, bytes: u64 },
    /// Bad header magic.
    InvalidMagic { path: PathBuf },
    /// A file version other than 1.
    UnsupportedFileVersion { path: PathBuf, version: u16 },
    /// A nonzero header reserved field.
    InvalidHeaderReserved { path: PathBuf, reserved: u16 },
    /// Bad frame count or payload length.
    BadFrameLength {
        path: PathBuf,
        offset: u64,
        count: u32,
        payload: u32,
    },
    /// A frame CRC-32C mismatch.
    FrameChecksum {
        path: PathBuf,
        offset: u64,
        expected: u32,
        got: u32,
    },
    /// A record CRC-32C mismatch.
    RecordChecksum {
        path: PathBuf,
        offset: u64,
        expected: u32,
        got: u32,
    },
    /// A record version other than 1.
    UnsupportedRecordVersion {
        path: PathBuf,
        offset: u64,
        version: u8,
    },
    /// A nonzero record reserved field.
    InvalidRecordReserved {
        path: PathBuf,
        offset: u64,
        reserved: u16,
    },
    /// Invalid record move bits.
    InvalidRecordMove {
        path: PathBuf,
        offset: u64,
        bits: u16,
    },
    /// A record length above 1023.
    InvalidRecordLength {
        path: PathBuf,
        offset: u64,
        length: u16,
    },
    /// A record limit byte in 100..=254.
    InvalidRecordLimit {
        path: PathBuf,
        offset: u64,
        limit: u8,
    },
    /// A fact with an unencodable move.
    InvalidInputMove { path: PathBuf, key: u64, bits: u16 },
    /// A fact length above 1023.
    InvalidInputLength {
        path: PathBuf,
        key: u64,
        length: u32,
    },
    /// A fact limit outside 0..=99 or ANY.
    InvalidInputLimit { path: PathBuf, key: u64, limit: u32 },
    /// A frame count outside 1..=1,048,576.
    FrameCount { path: PathBuf, count: usize },
    /// The database writer thread stopped unexpectedly.
    Worker { path: PathBuf },
}

impl Error {
    pub(crate) fn io(path: impl Into<PathBuf>, offset: u64, op: IoOp, source: io::Error) -> Error {
        Error::Io {
            path: path.into(),
            offset,
            op,
            source,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Io {
                path,
                offset,
                op,
                source,
            } => write!(
                out,
                "proofdb {}: {op} failed at offset {offset}: {source}: check the path, \
                 permissions and free disk space, then retry",
                path.display()
            ),
            Error::InvalidPath { path } => write!(
                out,
                "proofdb {}: path has no file name at offset 0: use a file name inside \
                 an existing directory",
                path.display()
            ),
            Error::TruncatedHeader { path, bytes } => write!(
                out,
                "proofdb {}: header is {bytes} bytes at offset 0 (expected 12): \
                 restore the file from a backup or start a new database",
                path.display()
            ),
            Error::InvalidMagic { path } => write!(
                out,
                "proofdb {}: bad magic at offset 0 (expected 470M1PDB): \
                 restore the file from a backup or start a new database",
                path.display()
            ),
            Error::UnsupportedFileVersion { path, version } => write!(
                out,
                "proofdb {}: file version {version} at offset 8 (supported: 1): \
                 upgrade 470MI or use a version-1 database",
                path.display()
            ),
            Error::InvalidHeaderReserved { path, reserved } => write!(
                out,
                "proofdb {}: header reserved field {reserved} at offset 10 (must be 0): \
                 restore the file from a backup or start a new database",
                path.display()
            ),
            Error::BadFrameLength {
                path,
                offset,
                count,
                payload,
            } => write!(
                out,
                "proofdb {}: bad frame length at offset {offset} (count {count}, payload \
                 {payload} bytes; expected count 1..=1048576 and payload = count * 20): \
                 restore the file from a backup or start a new database",
                path.display()
            ),
            Error::FrameChecksum {
                path,
                offset,
                expected,
                got,
            } => write!(
                out,
                "proofdb {}: frame checksum mismatch at offset {offset} \
                 (expected 0x{expected:08x}, got 0x{got:08x}): restore the file from a \
                 backup or re-run compaction from an intact copy",
                path.display()
            ),
            Error::RecordChecksum {
                path,
                offset,
                expected,
                got,
            } => write!(
                out,
                "proofdb {}: record checksum mismatch at offset {offset} \
                 (expected 0x{expected:08x}, got 0x{got:08x}): restore the file from a \
                 backup or re-run compaction from an intact copy",
                path.display()
            ),
            Error::UnsupportedRecordVersion {
                path,
                offset,
                version,
            } => write!(
                out,
                "proofdb {}: record version {version} at offset {offset} (supported: 1): \
                 upgrade 470MI or use a version-1 database",
                path.display()
            ),
            Error::InvalidRecordReserved {
                path,
                offset,
                reserved,
            } => write!(
                out,
                "proofdb {}: record reserved field {reserved} at offset {offset} \
                 (must be 0): restore the file from a backup or start a new database",
                path.display()
            ),
            Error::InvalidRecordMove { path, offset, bits } => write!(
                out,
                "proofdb {}: invalid record move bits 0x{bits:04x} at offset {offset} \
                 (must be 0 or from/to/kind in proof_bits form): restore the file from a \
                 backup or start a new database",
                path.display()
            ),
            Error::InvalidRecordLength {
                path,
                offset,
                length,
            } => write!(
                out,
                "proofdb {}: record length {length} at offset {offset} \
                 (supported: 0..=1023): restore the file from a backup or start a new \
                 database",
                path.display()
            ),
            Error::InvalidRecordLimit {
                path,
                offset,
                limit,
            } => write!(
                out,
                "proofdb {}: record limit {limit} at offset {offset} \
                 (supported: 0..=99 or 255 for any): restore the file from a backup or \
                 start a new database",
                path.display()
            ),
            Error::InvalidInputMove { path, key, bits } => write!(
                out,
                "proofdb {}: invalid input move bits 0x{bits:04x} for key {key}: use a \
                 legal proof move or no move",
                path.display()
            ),
            Error::InvalidInputLength { path, key, length } => write!(
                out,
                "proofdb {}: invalid input length {length} for key {key} \
                 (supported: 0..=1023): use a fact with length at most 1023",
                path.display()
            ),
            Error::InvalidInputLimit { path, key, limit } => write!(
                out,
                "proofdb {}: invalid input limit {limit} for key {key} \
                 (supported: 0..=99 or ANY): use a fact with a supported limit",
                path.display()
            ),
            Error::FrameCount { path, count } => write!(
                out,
                "proofdb {}: frame record count {count} is outside 1..=1048576: \
                 write one or more frames of at most 1048576 records",
                path.display()
            ),
            Error::Worker { path } => write!(
                out,
                "proofdb {}: writer thread stopped unexpectedly at offset 0: \
                 rerun; earlier committed entries remain intact",
                path.display()
            ),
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
