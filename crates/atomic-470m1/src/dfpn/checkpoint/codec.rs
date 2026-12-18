//! The checkpoint file's low-level bytes: header and section framing,
//! Size note: header, section framing, CRC and metadata encoding live together
//! so the file layout has one home; split only with a format-change plan.
//! metadata encoding, streaming CRC-32C writers/readers and versioned
//! validation.

use std::io::{self, Read, Write};

use super::CheckpointMeta;
use super::error::Error;
use crate::store::crc::Hasher;

pub(super) const MAGIC: &[u8; 8] = b"470M1CKP";
pub(super) const FOOTER: &[u8; 8] = b"470M1END";
pub(super) const VERSION: u16 = 1;
/// magic 8 + version 2 + reserved 2 + generation 8 + fingerprint 8 +
/// total_len 8 + sections 4.
pub(super) const HEADER_LEN: usize = 40;
/// tag 1 + len 8 + crc 4.
pub(super) const SECTION_HEADER: usize = 13;
pub(super) const FOOTER_LEN: usize = 8;

#[derive(Clone, Copy, Debug)]
pub(super) struct FileHeader {
    pub generation: u64,
    pub fingerprint: u64,
    pub total_len: u64,
    pub sections: u32,
}

pub(super) struct Out<'a, W: Write> {
    out: &'a mut W,
    pub written: u64,
}

impl<'a, W: Write> Out<'a, W> {
    pub(super) fn new(out: &'a mut W) -> Out<'a, W> {
        Out { out, written: 0 }
    }

    pub(super) fn raw(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.out
            .write_all(bytes)
            .map_err(|source| Error::io("write", source))?;
        self.written += bytes.len() as u64;
        Ok(())
    }

    pub(super) fn u8(&mut self, value: u8) -> Result<(), Error> {
        self.raw(&[value])
    }

    pub(super) fn u16(&mut self, value: u16) -> Result<(), Error> {
        self.raw(&value.to_le_bytes())
    }

    pub(super) fn u32(&mut self, value: u32) -> Result<(), Error> {
        self.raw(&value.to_le_bytes())
    }

    pub(super) fn u64(&mut self, value: u64) -> Result<(), Error> {
        self.raw(&value.to_le_bytes())
    }

    /// Writes a section header and streams its payload through `fill`,
    /// checking that `fill` wrote exactly `len` bytes and returning the
    /// payload's CRC-32C.
    pub(super) fn section<F>(&mut self, tag: u8, len: u64, fill: F) -> Result<u32, Error>
    where
        F: FnOnce(&mut SectionOut<'_, '_, W>) -> Result<(), Error>,
    {
        self.u8(tag)?;
        self.u64(len)?;
        let start = self.written;
        let mut section = SectionOut {
            out: self.out,
            written: &mut self.written,
            hasher: Hasher::new(),
        };
        fill(&mut section)?;
        let SectionOut {
            written, hasher, ..
        } = section;
        let written_now = *written;
        if written_now - start != len {
            return Err(Error::format(
                "section length",
                format!("wrote {} bytes, header said {len}", written_now - start),
            ));
        }
        let crc = hasher.finish();
        self.u32(crc)?;
        Ok(crc)
    }
}

pub(super) struct SectionOut<'a, 'b, W: Write> {
    out: &'a mut W,
    written: &'b mut u64,
    hasher: Hasher,
}

impl<W: Write> SectionOut<'_, '_, W> {
    pub(super) fn raw(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.out
            .write_all(bytes)
            .map_err(|source| Error::io("write", source))?;
        self.hasher.update(bytes);
        *self.written += bytes.len() as u64;
        Ok(())
    }

    pub(super) fn u8(&mut self, value: u8) -> Result<(), Error> {
        self.raw(&[value])
    }

    pub(super) fn u32(&mut self, value: u32) -> Result<(), Error> {
        self.raw(&value.to_le_bytes())
    }

    pub(super) fn u64(&mut self, value: u64) -> Result<(), Error> {
        self.raw(&value.to_le_bytes())
    }

    pub(super) fn bool(&mut self, value: bool) -> Result<(), Error> {
        self.u8(u8::from(value))
    }

    pub(super) fn string(&mut self, value: &str) -> Result<(), Error> {
        self.u64(value.len() as u64)?;
        self.raw(value.as_bytes())
    }
}

pub(super) struct In<'a, R: Read> {
    pub(super) input: &'a mut R,
    pub(super) read: u64,
    pub(super) file_len: u64,
}

impl<'a, R: Read> In<'a, R> {
    pub(super) fn new(input: &'a mut R, file_len: u64) -> In<'a, R> {
        In {
            input,
            read: 0,
            file_len,
        }
    }

    pub(super) fn raw(&mut self, bytes: &mut [u8]) -> Result<(), Error> {
        self.input.read_exact(bytes).map_err(|source| {
            if source.kind() == io::ErrorKind::UnexpectedEof {
                Error::TailTruncated {
                    have: self.file_len,
                    need: self.file_len + 1,
                }
            } else {
                Error::io("read", source)
            }
        })?;
        self.read += bytes.len() as u64;
        Ok(())
    }

    pub(super) fn u8(&mut self) -> Result<u8, Error> {
        let mut byte = [0; 1];
        self.raw(&mut byte)?;
        Ok(byte[0])
    }

    pub(super) fn u16(&mut self) -> Result<u16, Error> {
        let mut bytes = [0; 2];
        self.raw(&mut bytes)?;
        Ok(u16::from_le_bytes(bytes))
    }

    pub(super) fn u32(&mut self) -> Result<u32, Error> {
        let mut bytes = [0; 4];
        self.raw(&mut bytes)?;
        Ok(u32::from_le_bytes(bytes))
    }

    pub(super) fn u64(&mut self) -> Result<u64, Error> {
        let mut bytes = [0; 8];
        self.raw(&mut bytes)?;
        Ok(u64::from_le_bytes(bytes))
    }
}

pub(super) struct SectionIn<'a, 'b, R: Read> {
    input: &'a mut R,
    read: &'b mut u64,
    file_len: u64,
    hasher: Hasher,
    left: u64,
}

impl<'a, 'b, R: Read> SectionIn<'a, 'b, R> {
    pub(super) fn new(
        input: &'a mut R,
        read: &'b mut u64,
        file_len: u64,
        len: u64,
    ) -> SectionIn<'a, 'b, R> {
        SectionIn {
            input,
            read,
            file_len,
            hasher: Hasher::new(),
            left: len,
        }
    }

    pub(super) fn finish(self) -> Result<u32, Error> {
        if self.left != 0 {
            return Err(Error::format(
                "section payload",
                format!("{} bytes left unread", self.left),
            ));
        }
        Ok(self.hasher.finish())
    }

    pub(super) fn raw(&mut self, bytes: &mut [u8]) -> Result<(), Error> {
        if bytes.len() as u64 > self.left {
            return Err(Error::TailCorrupt {
                have: self.file_len,
                declared: self.file_len + 1,
            });
        }
        self.input.read_exact(bytes).map_err(|source| {
            if source.kind() == io::ErrorKind::UnexpectedEof {
                Error::TailTruncated {
                    have: self.file_len,
                    need: self.file_len + 1,
                }
            } else {
                Error::io("read", source)
            }
        })?;
        self.hasher.update(bytes);
        *self.read += bytes.len() as u64;
        self.left -= bytes.len() as u64;
        Ok(())
    }

    pub(super) fn u8(&mut self) -> Result<u8, Error> {
        let mut byte = [0; 1];
        self.raw(&mut byte)?;
        Ok(byte[0])
    }

    pub(super) fn u32(&mut self) -> Result<u32, Error> {
        let mut bytes = [0; 4];
        self.raw(&mut bytes)?;
        Ok(u32::from_le_bytes(bytes))
    }

    pub(super) fn u64(&mut self) -> Result<u64, Error> {
        let mut bytes = [0; 8];
        self.raw(&mut bytes)?;
        Ok(u64::from_le_bytes(bytes))
    }

    pub(super) fn bool(&mut self) -> Result<bool, Error> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Error::format("flag", "expected 0 or 1")),
        }
    }

    pub(super) fn string(&mut self) -> Result<String, Error> {
        let len = self.u64()?;
        if len > 1 << 20 {
            return Err(Error::format(
                "string length",
                format!("{len} is too large"),
            ));
        }
        let mut bytes = vec![0; len as usize];
        self.raw(&mut bytes)?;
        String::from_utf8(bytes).map_err(|_| Error::format("string", "not valid UTF-8"))
    }

    pub(super) fn bytes(&mut self, len: usize) -> Result<Vec<u8>, Error> {
        if len as u64 > self.left {
            return Err(Error::TailCorrupt {
                have: self.file_len,
                declared: self.file_len + 1,
            });
        }
        let mut bytes = vec![0; len];
        self.raw(&mut bytes)?;
        Ok(bytes)
    }

    pub(super) fn left(&self) -> u64 {
        self.left
    }
}

/// Encodes a payload into memory with the same writer shape as a file
/// section.
pub(super) fn encode_vec<F>(fill: F) -> Result<Vec<u8>, Error>
where
    F: FnOnce(&mut SectionOut<'_, '_, Vec<u8>>) -> Result<(), Error>,
{
    let mut bytes = Vec::new();
    let mut written = 0u64;
    {
        let mut out = SectionOut {
            out: &mut bytes,
            written: &mut written,
            hasher: Hasher::new(),
        };
        fill(&mut out)?;
    }
    Ok(bytes)
}

/// A section payload in memory, for the metadata header probe.
pub(super) fn decode_vec<F, T>(bytes: &[u8], fill: F) -> Result<T, Error>
where
    F: FnOnce(&mut SectionIn<'_, '_, &[u8]>) -> Result<T, Error>,
{
    let mut input = bytes;
    let mut read = 0u64;
    let mut section = SectionIn {
        input: &mut input,
        read: &mut read,
        file_len: bytes.len() as u64,
        hasher: Hasher::new(),
        left: bytes.len() as u64,
    };
    fill(&mut section)
}

/// A 64-bit FNV-1a fingerprint of the metadata bytes.
pub(super) fn fingerprint(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub(super) fn encode_header(
    out: &mut Out<'_, impl Write>,
    header: FileHeader,
) -> Result<(), Error> {
    out.raw(MAGIC)?;
    out.u16(VERSION)?;
    out.u16(0)?;
    out.u64(header.generation)?;
    out.u64(header.fingerprint)?;
    out.u64(header.total_len)?;
    out.u32(header.sections)
}

pub(super) fn decode_header(input: &mut In<'_, impl Read>) -> Result<FileHeader, Error> {
    let mut magic = [0; 8];
    input.raw(&mut magic)?;
    if &magic != MAGIC {
        return Err(Error::BadMagic { got: magic });
    }
    let version = input.u16()?;
    if version != VERSION {
        return Err(Error::Version { version });
    }
    let reserved = input.u16()?;
    if reserved != 0 {
        return Err(Error::Reserved { reserved });
    }
    Ok(FileHeader {
        generation: input.u64()?,
        fingerprint: input.u64()?,
        total_len: input.u64()?,
        sections: input.u32()?,
    })
}

pub(super) fn encode_meta(meta: &CheckpointMeta) -> Vec<u8> {
    fn put_str(bytes: &mut Vec<u8>, text: &str) {
        bytes.extend_from_slice(&(text.len() as u64).to_le_bytes());
        bytes.extend_from_slice(text.as_bytes());
    }
    fn put_opt_str(bytes: &mut Vec<u8>, text: &Option<String>) {
        match text {
            Some(text) => {
                bytes.push(1);
                put_str(bytes, text);
            }
            None => bytes.push(0),
        }
    }
    let mut bytes = Vec::new();
    put_str(&mut bytes, &meta.root_fen);
    put_str(&mut bytes, &meta.attacker);
    put_str(&mut bytes, &meta.guide);
    bytes.push(u8::from(meta.grade));
    bytes.extend_from_slice(&meta.seed.to_le_bytes());
    put_str(&mut bytes, &meta.model_digest);
    put_str(&mut bytes, &meta.network_digest);
    bytes.extend_from_slice(&(meta.memory_mb as u64).to_le_bytes());
    bytes.extend_from_slice(&(meta.table_mb as u64).to_le_bytes());
    bytes.extend_from_slice(&(meta.proofs_mb as u64).to_le_bytes());
    bytes.extend_from_slice(&(meta.memo_mb as u64).to_le_bytes());
    match meta.eval_limit {
        Some(limit) => {
            bytes.push(1);
            bytes.extend_from_slice(&limit.to_le_bytes());
        }
        None => bytes.push(0),
    }
    match meta.move_limit {
        Some(limit) => {
            bytes.push(1);
            bytes.extend_from_slice(&limit.to_le_bytes());
        }
        None => bytes.push(0),
    }
    put_opt_str(&mut bytes, &meta.db_path);
    bytes.extend_from_slice(&meta.db_prefix_bytes.to_le_bytes());
    bytes.extend_from_slice(&meta.db_prefix_entries.to_le_bytes());
    bytes
}

pub(super) fn decode_meta(bytes: &[u8]) -> Result<CheckpointMeta, Error> {
    let mut at = 0usize;
    let take = |at: &mut usize, n: usize| -> Result<&[u8], Error> {
        let end = at
            .checked_add(n)
            .filter(|&end| end <= bytes.len())
            .ok_or_else(|| Error::format("metadata", "truncated"))?;
        let slice = &bytes[*at..end];
        *at = end;
        Ok(slice)
    };
    let str_at = |at: &mut usize| -> Result<String, Error> {
        let raw: [u8; 8] = take(at, 8)?
            .try_into()
            .map_err(|_| Error::format("metadata", "truncated length"))?;
        let len = u64::from_le_bytes(raw) as usize;
        if len > 1 << 20 {
            return Err(Error::format("metadata", "string length too large"));
        }
        let raw = take(at, len)?;
        String::from_utf8(raw.to_vec())
            .map_err(|_| Error::format("metadata", "string is not UTF-8"))
    };
    let opt_str = |at: &mut usize| -> Result<Option<String>, Error> {
        match take(at, 1)?[0] {
            0 => Ok(None),
            1 => Ok(Some(str_at(at)?)),
            _ => Err(Error::format("metadata", "bad optional flag")),
        }
    };
    let u64_at = |at: &mut usize| -> Result<u64, Error> {
        let raw: [u8; 8] = take(at, 8)?
            .try_into()
            .map_err(|_| Error::format("metadata", "truncated integer"))?;
        Ok(u64::from_le_bytes(raw))
    };
    let root_fen = str_at(&mut at)?;
    let attacker = str_at(&mut at)?;
    let guide = str_at(&mut at)?;
    let grade = match take(&mut at, 1)?[0] {
        0 => false,
        1 => true,
        _ => return Err(Error::format("metadata", "bad grade flag")),
    };
    let seed = u64_at(&mut at)?;
    let model_digest = str_at(&mut at)?;
    let network_digest = str_at(&mut at)?;
    let memory_mb = u64_at(&mut at)? as usize;
    let table_mb = u64_at(&mut at)? as usize;
    let proofs_mb = u64_at(&mut at)? as usize;
    let memo_mb = u64_at(&mut at)? as usize;
    let eval_limit = match take(&mut at, 1)?[0] {
        0 => None,
        1 => Some(u64_at(&mut at)?),
        _ => return Err(Error::format("metadata", "bad eval limit flag")),
    };
    let move_limit = match take(&mut at, 1)?[0] {
        0 => None,
        1 => {
            let raw: [u8; 4] = take(&mut at, 4)?
                .try_into()
                .map_err(|_| Error::format("metadata", "truncated move limit"))?;
            Some(u32::from_le_bytes(raw))
        }
        _ => return Err(Error::format("metadata", "bad move limit flag")),
    };
    let db_path = opt_str(&mut at)?;
    let db_prefix_bytes = u64_at(&mut at)?;
    let db_prefix_entries = u64_at(&mut at)?;
    if at != bytes.len() {
        return Err(Error::format("metadata", "trailing bytes"));
    }
    Ok(CheckpointMeta {
        root_fen,
        attacker,
        guide,
        grade,
        seed,
        model_digest,
        network_digest,
        memory_mb,
        table_mb,
        proofs_mb,
        memo_mb,
        eval_limit,
        move_limit,
        db_path,
        db_prefix_bytes,
        db_prefix_entries,
    })
}
