//! Opt-in full-state checkpoints for long searches: a versioned, checksummed
//! Size note: the public checkpoint API and file layout sequence stay together
//! because the section order, validation and recovery contract is one unit.
//! file carrying the config fingerprint, the search's explicit descent
//! frames, its guide state and its tables. The app owns the file's atomic
//! replacement and previous-generation retention; the library owns the codec
//! and the exact resumable descent.

mod codec;
mod engine;
mod error;
mod frame;
mod state;

use crate::board::{Color, Position};
use std::io::{Read, Seek, SeekFrom, Write};

use super::*;
pub use error::Error;

use codec::{
    FOOTER, FOOTER_LEN, HEADER_LEN, In, Out, SECTION_HEADER, SectionIn, decode_header, decode_meta,
    encode_header, encode_meta, fingerprint,
};
pub(super) use frame::Frame;
use state::{
    proofs_len, proofs_shape, read_proofs, read_table, table_len, table_shape, write_proofs,
    write_table,
};

/// The metadata a checkpoint carries and a resume validates field by field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckpointMeta {
    pub root_fen: String,
    pub attacker: String,
    pub guide: String,
    pub grade: bool,
    pub seed: u64,
    pub model_digest: String,
    pub network_digest: String,
    pub memory_mb: usize,
    pub table_mb: usize,
    pub proofs_mb: usize,
    pub memo_mb: usize,
    pub eval_limit: Option<u64>,
    pub move_limit: Option<u32>,
    pub db_path: Option<String>,
    pub db_prefix_bytes: u64,
    pub db_prefix_entries: u64,
}

impl CheckpointMeta {
    /// Validates the saved run's configuration against the current run's,
    /// naming the first differing field and a remedy.
    pub fn check_config(&self, current: &CheckpointMeta) -> Result<(), Error> {
        let compare = |field, saved: String, current: String, remedy| {
            if saved == current {
                Ok(())
            } else {
                Err(Error::mismatch(field, saved, current, remedy))
            }
        };
        compare(
            "root position",
            self.root_fen.clone(),
            current.root_fen.clone(),
            "resume the same FEN or start a new checkpoint",
        )?;
        compare(
            "attacker",
            self.attacker.clone(),
            current.attacker.clone(),
            "use the same FEN and side to move",
        )?;
        compare(
            "guide",
            self.guide.clone(),
            current.guide.clone(),
            "use the same --guide or start a new checkpoint",
        )?;
        compare(
            "grade",
            self.grade.to_string(),
            current.grade.to_string(),
            "use the same --grade setting",
        )?;
        compare(
            "seed",
            self.seed.to_string(),
            current.seed.to_string(),
            "use the same --seed",
        )?;
        compare(
            "model digest",
            self.model_digest.clone(),
            current.model_digest.clone(),
            "use the same model data or start a new checkpoint",
        )?;
        compare(
            "network digest",
            self.network_digest.clone(),
            current.network_digest.clone(),
            "use the same network data or start a new checkpoint",
        )?;
        compare(
            "memory",
            self.memory_mb.to_string(),
            current.memory_mb.to_string(),
            "use the same --memory",
        )?;
        compare(
            "memory split",
            format!("{}/{}/{}", self.table_mb, self.proofs_mb, self.memo_mb),
            format!(
                "{}/{}/{}",
                current.table_mb, current.proofs_mb, current.memo_mb
            ),
            "use the same --memory and --memo so the table shares match",
        )?;
        compare(
            "eval limit",
            format!("{:?}", self.eval_limit),
            format!("{:?}", current.eval_limit),
            "use the same --evals",
        )?;
        compare(
            "move limit",
            format!("{:?}", self.move_limit),
            format!("{:?}", current.move_limit),
            "use the same move limit",
        )?;
        compare(
            "db",
            format!("{:?}", self.db_path),
            format!("{:?}", current.db_path),
            "use the same --db path (or no --db) as the saved run",
        )?;
        Ok(())
    }
}

/// What reading or writing a checkpoint produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckpointInfo {
    pub generation: u64,
    pub bytes: u64,
}

/// What the header probe read, for the app's current/previous choice.
#[derive(Clone, Debug)]
pub struct HeaderInfo {
    pub generation: u64,
    pub meta: CheckpointMeta,
    pub total_len: u64,
}

/// Which a checkpointable search stopped for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolveOutcome {
    Finished(Option<u32>),
    Paused,
}

const TAG_META: u8 = 1;
const TAG_STATE: u8 = 2;
const TAG_TABLE: u8 = 3;
const TAG_PROOFS: u8 = 4;
const SECTIONS: u32 = 4;

/// Reads and validates a checkpoint's header, metadata section, length and
/// footer without touching search state.
pub fn read_header<R: Read + Seek>(input: &mut R, file_len: u64) -> Result<HeaderInfo, Error> {
    if file_len < (HEADER_LEN + SECTION_HEADER + FOOTER_LEN) as u64 {
        return Err(Error::TailTruncated {
            have: file_len,
            need: (HEADER_LEN + SECTION_HEADER + FOOTER_LEN) as u64,
        });
    }
    input
        .seek(SeekFrom::End(-(FOOTER_LEN as i64)))
        .map_err(|source| Error::io("seek", source))?;
    let mut footer = [0; FOOTER_LEN];
    input
        .read_exact(&mut footer)
        .map_err(|source| Error::io("read", source))?;
    if &footer != FOOTER {
        return Err(Error::TailCorrupt {
            have: file_len,
            declared: file_len,
        });
    }
    input
        .seek(SeekFrom::Start(0))
        .map_err(|source| Error::io("seek", source))?;
    let mut file = input;
    let mut input = In::new(&mut file, file_len);
    let header = decode_header(&mut input)?;
    if file_len < header.total_len {
        return Err(Error::TailTruncated {
            have: file_len,
            need: header.total_len,
        });
    }
    if file_len > header.total_len {
        return Err(Error::TailCorrupt {
            have: file_len,
            declared: header.total_len,
        });
    }
    if header.sections != SECTIONS {
        return Err(Error::format(
            "section count",
            format!("expected {SECTIONS}, got {}", header.sections),
        ));
    }
    let tag = input.u8()?;
    if tag != TAG_META {
        return Err(Error::format(
            "section order",
            "first section is not metadata",
        ));
    }
    let len = input.u64()?;
    if len > 1 << 20 {
        return Err(Error::format("metadata", "section too large"));
    }
    let crc = {
        let mut meta_bytes = vec![0; len as usize];
        {
            let mut section = SectionIn::new(&mut *input.input, &mut input.read, file_len, len);
            section.raw(&mut meta_bytes)?;
            let got = section.finish()?;
            let stored = input.u32()?;
            if stored != got {
                return Err(Error::Checksum {
                    section: "metadata",
                    expected: got,
                    got: stored,
                });
            }
        }
        meta_bytes
    };
    if fingerprint(&crc) != header.fingerprint {
        return Err(Error::Fingerprint {
            expected: fingerprint(&crc),
            got: header.fingerprint,
        });
    }
    let meta = decode_meta(&crc)?;
    Ok(HeaderInfo {
        generation: header.generation,
        meta,
        total_len: header.total_len,
    })
}

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// Writes a complete checkpoint file to `out`, returning its generation
    /// and byte count.
    pub fn write_checkpoint(
        &self,
        meta: &CheckpointMeta,
        generation: u64,
        out: &mut impl Write,
    ) -> Result<CheckpointInfo, Error> {
        let meta_bytes = encode_meta(meta);
        let state_bytes = self.encode_state()?;
        let (clusters, words, set, filtering, inserted) = table_shape(self.table());
        let t_len = table_len(clusters, words.len());
        let (slots, used) = proofs_shape(self.proofs());
        let p_len = proofs_len(slots);
        let total_len = HEADER_LEN as u64
            + SECTIONS as u64 * SECTION_HEADER as u64
            + meta_bytes.len() as u64
            + state_bytes.len() as u64
            + t_len
            + p_len
            + FOOTER_LEN as u64;
        let header = codec::FileHeader {
            generation,
            fingerprint: fingerprint(&meta_bytes),
            total_len,
            sections: SECTIONS,
        };
        let mut buffered = std::io::BufWriter::with_capacity(1 << 20, out);
        let result = (|| {
            let mut writer = Out::new(&mut buffered);
            encode_header(&mut writer, header)?;
            writer.section(TAG_META, meta_bytes.len() as u64, |section| {
                section.raw(&meta_bytes)
            })?;
            writer.section(TAG_STATE, state_bytes.len() as u64, |section| {
                section.raw(&state_bytes)
            })?;
            writer.section(TAG_TABLE, t_len, |section| {
                write_table(
                    section,
                    self.table(),
                    clusters,
                    &words,
                    set,
                    filtering,
                    inserted,
                )
            })?;
            writer.section(TAG_PROOFS, p_len, |section| {
                write_proofs(section, self.proofs(), slots, used)
            })?;
            writer.raw(FOOTER)?;
            if writer.written != total_len {
                return Err(Error::format(
                    "checkpoint length",
                    format!("wrote {} bytes, expected {total_len}", writer.written),
                ));
            }
            Ok(CheckpointInfo {
                generation,
                bytes: total_len,
            })
        })();
        buffered
            .flush()
            .map_err(|source| Error::io("write", source))?;
        result
    }

    /// Validates and restores a complete checkpoint file, replacing this
    /// search's state. The search must have been built with the memory plan
    /// and guide the checkpoint expects.
    pub fn restore_checkpoint(
        &mut self,
        expected: &CheckpointMeta,
        input: &mut impl Read,
        file_len: u64,
    ) -> Result<CheckpointInfo, Error> {
        let mut buffered = std::io::BufReader::with_capacity(1 << 20, input);
        let mut input = In::new(&mut buffered, file_len);
        let header = decode_header(&mut input)?;
        if file_len < header.total_len {
            return Err(Error::TailTruncated {
                have: file_len,
                need: header.total_len,
            });
        }
        if file_len > header.total_len {
            return Err(Error::TailCorrupt {
                have: file_len,
                declared: header.total_len,
            });
        }
        if header.sections != SECTIONS {
            return Err(Error::format(
                "section count",
                format!("expected {SECTIONS}, got {}", header.sections),
            ));
        }
        let mut meta_seen = false;
        for _ in 0..SECTIONS {
            let tag = input.u8()?;
            let len = input.u64()?;
            match tag {
                TAG_META => {
                    if meta_seen || len > 1 << 20 {
                        return Err(Error::format("metadata", "bad tag order or length"));
                    }
                    meta_seen = true;
                    let mut bytes = vec![0; len as usize];
                    let crc =
                        read_section(&mut input, file_len, len, |section| section.raw(&mut bytes))?;
                    if fingerprint(&bytes) != header.fingerprint {
                        return Err(Error::Fingerprint {
                            expected: fingerprint(&bytes),
                            got: header.fingerprint,
                        });
                    }
                    let meta = decode_meta(&bytes)?;
                    meta.check_config(expected)?;
                    if meta.db_prefix_bytes != expected.db_prefix_bytes
                        || meta.db_prefix_entries != expected.db_prefix_entries
                    {
                        // The app uses the saved prefix; restore only checks
                        // the current run recorded it.
                    }
                    let _ = crc;
                }
                TAG_STATE => {
                    let crc = read_section(&mut input, file_len, len, |section| {
                        let bytes = section.bytes(len as usize)?;
                        self.decode_state(&bytes)
                            .map_err(|error| Error::format("state section", error.to_string()))
                    })?;
                    let _ = crc;
                }
                TAG_TABLE => {
                    let crc = read_section(&mut input, file_len, len, |section| {
                        read_table(section, self.table())
                    })?;
                    let _ = crc;
                }
                TAG_PROOFS => {
                    let crc = read_section(&mut input, file_len, len, |section| {
                        read_proofs(section, self.proofs())
                    })?;
                    let _ = crc;
                }
                other => {
                    return Err(Error::format(
                        "section tag",
                        format!("unknown section {other}"),
                    ));
                }
            }
        }
        let mut footer = [0; FOOTER_LEN];
        input.raw(&mut footer)?;
        if &footer != FOOTER {
            return Err(Error::Checksum {
                section: "footer",
                expected: 0,
                got: 0,
            });
        }
        if input.read != file_len {
            return Err(Error::TailCorrupt {
                have: file_len,
                declared: input.read,
            });
        }
        Ok(CheckpointInfo {
            generation: header.generation,
            bytes: file_len,
        })
    }
}

/// Reads one section's header (already consumed) and passes a section reader;
/// the caller consumes exactly `len` payload bytes, then the stored CRC is
/// checked here.
fn read_section<R: Read, F>(
    input: &mut In<'_, R>,
    file_len: u64,
    len: u64,
    fill: F,
) -> Result<u32, Error>
where
    F: FnOnce(&mut SectionIn<'_, '_, R>) -> Result<(), Error>,
{
    let mut section = SectionIn::new(&mut *input.input, &mut input.read, file_len, len);
    fill(&mut section)?;
    let got = section.finish()?;
    let stored = input.u32()?;
    if stored != got {
        return Err(Error::Checksum {
            section: "section",
            expected: got,
            got: stored,
        });
    }
    Ok(got)
}

// Keep the order-of-fields Unicode-facing helper near the metadata.
impl CheckpointMeta {
    /// The side to move name a run would record for `root`.
    pub fn attacker_name(root: &Position) -> String {
        if root.turn() == Color::White {
            "white".into()
        } else {
            "black".into()
        }
    }
}

#[cfg(test)]
mod tests;
