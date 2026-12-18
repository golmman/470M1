//! The proofdb v1 file header, frame codec, recovery load and the commit
//! append step.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use super::crc::crc32c;
use super::error::{Error, IoOp};
use super::record::{self, RECORD_LEN};
use super::{Fact, VERSION};

pub(super) const HEADER_LEN: usize = 12;
const MAGIC: &[u8; 8] = b"470M1PDB";

#[cfg(test)]
thread_local! {
    static DIR_SYNCS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub(super) fn reset_dir_syncs() {
    DIR_SYNCS.with(|counts| counts.set(0));
}

#[cfg(test)]
pub(super) fn dir_syncs() -> usize {
    DIR_SYNCS.with(std::cell::Cell::get)
}

/// The directory holding `path`, current directory for a bare file name.
pub(super) fn directory_of(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

/// Syncs the parent directory of `path`, making a new or renamed entry
/// durable.
pub(super) fn sync_directory(path: &Path, offset: u64) -> Result<(), Error> {
    let dir = File::open(directory_of(path))
        .map_err(|error| Error::io(path, offset, IoOp::SyncDir, error))?;
    dir.sync_all()
        .map_err(|error| Error::io(path, offset, IoOp::SyncDir, error))?;
    #[cfg(test)]
    DIR_SYNCS.with(|counts| counts.set(counts.get() + 1));
    Ok(())
}

/// The most records one frame may hold.
pub(super) const MAX_RECORDS: usize = 1_048_576;
/// The most payload bytes one frame may hold.
pub(super) const MAX_PAYLOAD: u32 = 20_971_520;
/// The bytes of frame overhead around its records: 8-byte header, 4-byte CRC.
const FRAME_OVERHEAD: u64 = 12;

/// The file's 12-byte v1 header.
pub(super) fn encode_header() -> [u8; HEADER_LEN] {
    let mut out = [0u8; HEADER_LEN];
    out[0..8].copy_from_slice(MAGIC);
    out[8..10].copy_from_slice(&VERSION.to_le_bytes());
    out[10..12].copy_from_slice(&0u16.to_le_bytes());
    out
}

/// Validates a file's header bytes.
pub(super) fn decode_header(bytes: &[u8], path: &Path) -> Result<(), Error> {
    if bytes.len() < HEADER_LEN {
        return Err(Error::TruncatedHeader {
            path: path.to_path_buf(),
            bytes: bytes.len() as u64,
        });
    }
    if !bytes.starts_with(MAGIC) {
        return Err(Error::InvalidMagic {
            path: path.to_path_buf(),
        });
    }
    let version = u16::from_le_bytes([bytes[8], bytes[9]]);
    if version != VERSION {
        return Err(Error::UnsupportedFileVersion {
            path: path.to_path_buf(),
            version,
        });
    }
    let reserved = u16::from_le_bytes([bytes[10], bytes[11]]);
    if reserved != 0 {
        return Err(Error::InvalidHeaderReserved {
            path: path.to_path_buf(),
            reserved,
        });
    }
    Ok(())
}

/// Checks a frame's record count before encoding.
pub(super) fn check_count(count: usize, path: &Path) -> Result<(), Error> {
    if count == 0 || count > MAX_RECORDS {
        return Err(Error::FrameCount {
            path: path.to_path_buf(),
            count,
        });
    }
    Ok(())
}

/// Encodes one frame of validated records: count, payload bytes, records,
/// then the frame CRC-32C over the header and records.
pub(super) fn encode_frame(records: &[(u64, Fact)], path: &Path) -> Result<Vec<u8>, Error> {
    check_count(records.len(), path)?;
    let payload = records
        .len()
        .checked_mul(RECORD_LEN)
        .filter(|&bytes| bytes <= MAX_PAYLOAD as usize)
        .ok_or_else(|| Error::FrameCount {
            path: path.to_path_buf(),
            count: records.len(),
        })?;
    let mut out = Vec::with_capacity(8 + payload + 4);
    out.extend_from_slice(&(records.len() as u32).to_le_bytes());
    out.extend_from_slice(&(payload as u32).to_le_bytes());
    for (key, fact) in records {
        let bytes = record::encode(*key, fact, path)?;
        out.extend_from_slice(&bytes);
    }
    let checksum = crc32c(&out);
    out.extend_from_slice(&checksum.to_le_bytes());
    Ok(out)
}

/// What a load read from an existing file, before replay derives live facts.
pub(super) struct Loaded {
    pub(super) records: Vec<(u64, Fact)>,
    pub(super) frames: u64,
    pub(super) bytes: u64,
    pub(super) ignored_tail_bytes: u64,
}

/// Reads all complete frames from `path`; `None` means the path is absent.
pub(super) fn load(path: &Path) -> Result<Option<Loaded>, Error> {
    load_limited(path, None)
}

/// Reads the committed frames up to exactly `limit` bytes, validating them;
/// a prefix that ends inside a frame or past the file is an error.
pub(super) fn load_prefix(path: &Path, limit: u64) -> Result<Loaded, Error> {
    if limit == 0 {
        if let Some(loaded) = load_limited(path, Some(0))? {
            return Ok(loaded);
        }
        return Ok(Loaded {
            records: Vec::new(),
            frames: 0,
            bytes: 0,
            ignored_tail_bytes: 0,
        });
    }
    load_limited(path, Some(limit))?.ok_or_else(|| {
        Error::io(
            path,
            0,
            IoOp::Read,
            io::Error::new(
                io::ErrorKind::NotFound,
                "the database is missing but the checkpoint records a prefix",
            ),
        )
    })
}

fn load_limited(path: &Path, limit: Option<u64>) -> Result<Option<Loaded>, Error> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return if limit.is_some() {
                Err(Error::io(path, 0, IoOp::Read, error))
            } else {
                Ok(None)
            };
        }
        Err(error) => return Err(Error::io(path, 0, IoOp::Read, error)),
    };
    decode_header(&bytes, path)?;
    let file_len = bytes.len() as u64;
    let mut offset = HEADER_LEN as u64;
    let mut records = Vec::new();
    let mut frames = 0u64;
    let mut ignored_tail_bytes = 0u64;
    let end = match limit {
        Some(limit) => {
            if limit > file_len {
                return Err(Error::io(
                    path,
                    0,
                    IoOp::Read,
                    io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        format!(
                            "the database is {file_len} bytes, shorter than the checkpoint                              prefix {limit}"
                        ),
                    ),
                ));
            }
            if limit < HEADER_LEN as u64 {
                return Err(Error::BadFrameLength {
                    path: path.to_path_buf(),
                    offset: limit,
                    count: 0,
                    payload: 0,
                });
            }
            limit
        }
        None => file_len,
    };

    while offset < end {
        let remain = end - offset;
        // A tail shorter than the full frame header plus checksum minimum is
        // incomplete, not a corrupt frame.
        if remain < FRAME_OVERHEAD {
            ignored_tail_bytes = remain;
            break;
        }
        let start = offset as usize;
        let count = u32::from_le_bytes([
            bytes[start],
            bytes[start + 1],
            bytes[start + 2],
            bytes[start + 3],
        ]);
        let payload = u32::from_le_bytes([
            bytes[start + 4],
            bytes[start + 5],
            bytes[start + 6],
            bytes[start + 7],
        ]);
        if count == 0
            || count as usize > MAX_RECORDS
            || payload > MAX_PAYLOAD
            || u64::from(payload) != u64::from(count) * RECORD_LEN as u64
        {
            return Err(Error::BadFrameLength {
                path: path.to_path_buf(),
                offset,
                count,
                payload,
            });
        }
        let total = FRAME_OVERHEAD + u64::from(payload);
        if remain < total {
            if limit.is_some() {
                return Err(Error::BadFrameLength {
                    path: path.to_path_buf(),
                    offset,
                    count,
                    payload,
                });
            }
            ignored_tail_bytes = remain;
            break;
        }
        let payload_start = start + 8;
        let payload_end = payload_start + payload as usize;
        let stored = u32::from_le_bytes([
            bytes[payload_end],
            bytes[payload_end + 1],
            bytes[payload_end + 2],
            bytes[payload_end + 3],
        ]);
        let calculated = crc32c(&bytes[start..payload_end]);
        if stored != calculated {
            return Err(Error::FrameChecksum {
                path: path.to_path_buf(),
                offset,
                expected: calculated,
                got: stored,
            });
        }
        for index in 0..count as usize {
            let record_start = payload_start + index * RECORD_LEN;
            let slice = &bytes[record_start..record_start + RECORD_LEN];
            let array: &[u8; RECORD_LEN] = slice.try_into().map_err(|_| Error::BadFrameLength {
                path: path.to_path_buf(),
                offset,
                count,
                payload,
            })?;
            let record_offset = offset + 8 + (index as u64) * RECORD_LEN as u64;
            records.push(record::decode(array, path, record_offset)?);
        }
        frames += 1;
        offset += total;
    }

    if limit.is_some() && offset != end {
        return Err(Error::BadFrameLength {
            path: path.to_path_buf(),
            offset,
            count: 0,
            payload: 0,
        });
    }
    Ok(Some(Loaded {
        records,
        frames,
        bytes: if limit.is_some() { end } else { file_len },
        ignored_tail_bytes: if limit.is_some() {
            0
        } else {
            ignored_tail_bytes
        },
    }))
}

/// Appends one encoded frame (and the header on a new file), then syncs.
/// `base_len` is the valid prefix length after any ignored tail is dropped.
pub(super) fn append(
    path: &Path,
    base_len: u64,
    new_file: bool,
    frame: &[u8],
) -> Result<u64, Error> {
    let mut open = OpenOptions::new();
    if new_file {
        open.write(true).create_new(true);
    } else {
        open.write(true).append(true);
    }
    let mut file = open
        .open(path)
        .map_err(|error| Error::io(path, base_len, IoOp::Open, error))?;
    if !new_file {
        file.set_len(base_len)
            .map_err(|error| Error::io(path, base_len, IoOp::Truncate, error))?;
    }
    let mut buffer = Vec::new();
    if new_file {
        buffer.extend_from_slice(&encode_header());
    }
    buffer.extend_from_slice(frame);
    match write_and_sync(path, base_len, &mut file, &buffer) {
        Ok(()) => {
            let new_len = base_len + buffer.len() as u64;
            if new_file && let Err(error) = sync_directory(path, new_len) {
                drop(file);
                let _ = fs::remove_file(path);
                return Err(error);
            }
            Ok(new_len)
        }
        Err(error) => {
            if new_file {
                drop(file);
                let _ = fs::remove_file(path);
            } else {
                let _ = file.set_len(base_len);
                let _ = file.sync_all();
            }
            Err(error)
        }
    }
}

fn write_and_sync(
    path: &Path,
    base_len: u64,
    file: &mut fs::File,
    buffer: &[u8],
) -> Result<(), Error> {
    file.write_all(buffer)
        .map_err(|error| Error::io(path, base_len, IoOp::Write, error))?;
    file.sync_all()
        .map_err(|error| Error::io(path, base_len, IoOp::Sync, error))
}
