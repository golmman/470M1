//! Deterministic proofdb compaction: sort the live facts, write a same-
//! directory temporary file in frames, sync, rename over the target and sync
//! the directory, cleaning up any temporary file on failure.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::Path;

use super::error::{Error, IoOp};
use super::{CompactReport, Fact, Store};
use super::{frame, record};

impl Store {
    /// Rewrites the database with only its live facts, sorted by
    /// `(key, length, limit, move)`, in frames of at most 1,048,576 records.
    /// A failed rewrite removes its temporary file and leaves the target
    /// file untouched.
    pub fn compact(&mut self) -> Result<CompactReport, Error> {
        let path = self.path.clone();
        let name = path
            .file_name()
            .ok_or_else(|| Error::InvalidPath { path: path.clone() })?
            .to_os_string();
        self.temp_counter = self.temp_counter.saturating_add(1);
        let temp_path = temp_path(&path, &name, self.temp_counter);
        remove_stale(&path, &name);

        let mut entries: Vec<(u64, Fact)> = Vec::with_capacity(self.live_entries as usize);
        for (&key, facts) in &self.live {
            for &fact in facts {
                entries.push((key, fact));
            }
        }
        entries.sort_by_key(|(key, fact)| (*key, fact.length, fact.limit, record::move_bits(fact)));

        let records_before = self.records;
        let bytes_before = self.bytes;
        let entries_count = entries.len() as u64;
        let dead_dropped = records_before.saturating_sub(entries_count);
        let (bytes_after, frames_after) =
            write_temp(&temp_path, &path, &entries, frame::MAX_RECORDS)?;

        let directory = directory_of(&path);
        let open_dir = match File::open(directory) {
            Ok(dir) => dir,
            Err(error) => {
                let _ = fs::remove_file(&temp_path);
                return Err(Error::io(&path, bytes_after, IoOp::SyncDir, error));
            }
        };
        if let Err(error) = fs::rename(&temp_path, &path) {
            let _ = fs::remove_file(&temp_path);
            return Err(Error::io(&path, bytes_after, IoOp::Rename, error));
        }
        open_dir
            .sync_all()
            .map_err(|error| Error::io(&path, bytes_after, IoOp::SyncDir, error))?;

        self.live_entries = entries_count;
        self.records = entries_count;
        self.frames = frames_after;
        self.bytes = bytes_after;
        self.ignored_tail_bytes = 0;
        self.pending.clear();
        Ok(CompactReport {
            entries: entries_count,
            records_before,
            records_after: entries_count,
            dead_dropped,
            bytes_before,
            bytes_after,
        })
    }
}

fn directory_of(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

fn temp_path(path: &Path, name: &OsString, counter: u64) -> std::path::PathBuf {
    let mut temp_name = OsString::from(".");
    temp_name.push(name);
    temp_name.push(format!(".{}.{}.tmp", std::process::id(), counter));
    path.with_file_name(temp_name)
}

/// Removes stale temporary files for this target, best effort.
fn remove_stale(path: &Path, name: &OsString) {
    let Some(name) = name.to_str() else {
        return;
    };
    let Ok(entries) = fs::read_dir(directory_of(path)) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(candidate) = entry.file_name().into_string() else {
            continue;
        };
        if is_temp_for(name, &candidate) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn is_temp_for(name: &str, candidate: &str) -> bool {
    let prefix = format!(".{name}.");
    let Some(middle) = candidate
        .strip_prefix(&prefix)
        .and_then(|rest| rest.strip_suffix(".tmp"))
    else {
        return false;
    };
    let mut parts = middle.split('.');
    let pid = parts.next();
    let counter = parts.next();
    parts.next().is_none()
        && pid.is_some_and(|part| part.parse::<u32>().is_ok())
        && counter.is_some_and(|part| part.parse::<u64>().is_ok())
}

/// Writes the canonical header and frames to a new temporary file, syncing
/// it; removes the temporary file if any step fails.
pub(super) fn write_temp(
    temp_path: &Path,
    target: &Path,
    entries: &[(u64, Fact)],
    chunk_size: usize,
) -> Result<(u64, u64), Error> {
    if chunk_size == 0 || chunk_size > frame::MAX_RECORDS {
        return Err(Error::FrameCount {
            path: target.to_path_buf(),
            count: chunk_size,
        });
    }
    let result = write_temp_inner(temp_path, target, entries, chunk_size);
    if result.is_err() {
        let _ = fs::remove_file(temp_path);
    }
    result
}

fn write_temp_inner(
    temp_path: &Path,
    target: &Path,
    entries: &[(u64, Fact)],
    chunk_size: usize,
) -> Result<(u64, u64), Error> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temp_path)
        .map_err(|error| Error::io(target, 0, IoOp::CreateTemp, error))?;
    let header = frame::encode_header();
    file.write_all(&header)
        .map_err(|error| Error::io(target, 0, IoOp::WriteTemp, error))?;
    let mut written = header.len() as u64;
    let mut frames = 0u64;
    for chunk in entries.chunks(chunk_size) {
        let bytes = frame::encode_frame(chunk, target)?;
        file.write_all(&bytes)
            .map_err(|error| Error::io(target, written, IoOp::WriteTemp, error))?;
        written += bytes.len() as u64;
        frames += 1;
    }
    file.sync_all()
        .map_err(|error| Error::io(target, written, IoOp::SyncTemp, error))?;
    Ok((written, frames))
}
