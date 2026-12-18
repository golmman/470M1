//! Checkpoint files at the edge: atomic temp-and-rename writes with directory
//! sync, keeping the previous valid generation as `PATH.prev`, and choosing
//! current or previous on a torn/corrupt tail.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use atomic_470m1::dfpn::checkpoint::read_header;
use atomic_470m1::dfpn::{
    CheckpointError, CheckpointInfo, CheckpointMeta, Dfpn, Guide, HeaderInfo,
};
use atomic_470m1::progress::Observer;
use atomic_470m1::proofs::ProofSink;

use crate::app::error::Error;

/// The sibling path holding the previous valid generation.
pub(crate) fn previous_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "checkpoint".into());
    path.with_file_name(format!("{name}.prev"))
}

fn directory(path: &Path) -> PathBuf {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_owned()
}

fn sync_directory(path: &Path) -> io::Result<()> {
    File::open(directory(path))?.sync_all()
}

fn temp_path(path: &Path, suffix: &str) -> io::Result<(PathBuf, File)> {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not a file name"))?;
    let dir = directory(path);
    loop {
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp = dir.join(format!(
            ".{}.{}.{}.{}.tmp",
            name.to_string_lossy(),
            suffix,
            std::process::id(),
            unique
        ));
        match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => return Ok((temp, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
}

/// Writes a checkpoint atomically, retaining the previous valid file as
/// `PATH.prev`; a failure removes the temporary and leaves both intact.
pub(crate) fn write<G, O, S>(
    search: &Dfpn<G, O, S>,
    meta: &CheckpointMeta,
    generation: u64,
    path: &Path,
) -> Result<CheckpointInfo, CheckpointError>
where
    G: Guide,
    O: Observer,
    S: ProofSink,
{
    let (temp, mut file) = temp_path(path, "ckpt").map_err(|source| CheckpointError::Io {
        op: "create temporary checkpoint",
        path: Some(path.display().to_string()),
        source,
    })?;
    let result = (|| {
        let info = search.write_checkpoint(meta, generation, &mut file)?;
        file.sync_all().map_err(|source| CheckpointError::Io {
            op: "sync checkpoint",
            path: Some(path.display().to_string()),
            source,
        })?;
        Ok::<_, CheckpointError>(info)
    })();
    drop(file);
    let info = match result {
        Ok(info) => info,
        Err(error) => {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
    };
    if let Err(source) = retain_previous(path) {
        let _ = fs::remove_file(&temp);
        return Err(CheckpointError::Io {
            op: "retain previous checkpoint",
            path: Some(path.display().to_string()),
            source,
        });
    }
    if let Err(source) = fs::rename(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(CheckpointError::Io {
            op: "rename checkpoint",
            path: Some(path.display().to_string()),
            source,
        });
    }
    sync_directory(path).map_err(|source| CheckpointError::Io {
        op: "sync checkpoint directory",
        path: Some(path.display().to_string()),
        source,
    })?;
    Ok(info)
}

/// Copies the current file's bytes to the `.prev` sibling without rewriting
/// the data: a hard link where the filesystem allows it, else a copy.
fn retain_previous(path: &Path) -> io::Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let prev = previous_path(path);
    let (temp, _) = temp_path(&prev, "prev")?;
    fs::remove_file(&temp)?;
    let result = fs::hard_link(path, &temp).or_else(|_| fs::copy(path, &temp).map(|_| ()));
    if let Err(error) = result {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    if let Err(error) = fs::rename(&temp, &prev) {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    sync_directory(&prev)
}

/// The chosen generation for a resume, with the previous-generation flag.
pub(crate) struct Chosen {
    pub path: PathBuf,
    pub file_len: u64,
    pub header: HeaderInfo,
    pub recovered: bool,
    pub tail_bytes: u64,
}

/// Chooses the current checkpoint or its `.prev` sibling: a torn or corrupt
/// tail falls back and reports the loss; bad magic, version or a metadata
/// checksum is a typed error with no fallback.
pub(crate) fn choose(path: &Path) -> Result<Chosen, Error> {
    let mut tail: Option<(u64, CheckpointError)> = None;
    for (index, candidate) in [path.to_path_buf(), previous_path(path)]
        .into_iter()
        .enumerate()
    {
        let mut file = match File::open(&candidate) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(source) => {
                return Err(Error::Checkpoint(CheckpointError::Io {
                    op: "open checkpoint",
                    path: Some(candidate.display().to_string()),
                    source,
                }));
            }
        };
        let file_len = file
            .metadata()
            .map_err(|source| {
                Error::Checkpoint(CheckpointError::Io {
                    op: "stat checkpoint",
                    path: Some(candidate.display().to_string()),
                    source,
                })
            })?
            .len();
        match read_header(&mut file, file_len) {
            Ok(header) => {
                let (recovered, tail_bytes) = match (index, &tail) {
                    (1, Some((bytes, _))) => (true, *bytes),
                    _ => (false, 0),
                };
                return Ok(Chosen {
                    path: candidate,
                    file_len,
                    header,
                    recovered,
                    tail_bytes,
                });
            }
            Err(error) if error.is_tail() => {
                if tail.is_none() {
                    tail = Some((file_len, error));
                }
                continue;
            }
            Err(error) => return Err(Error::Checkpoint(error)),
        }
    }
    Err(Error::Checkpoint(match tail {
        Some((_, error)) => error,
        None => CheckpointError::Io {
            op: "open checkpoint",
            path: Some(path.display().to_string()),
            source: io::Error::new(io::ErrorKind::NotFound, "the checkpoint file is missing"),
        },
    }))
}
