//! Saving and restoring one search's complete state: its scalars, guide
//! Size note: scalar, guide, table and proof-table state round-trip together so
//! every shape check lives beside the section it restores.
//! state and explicit descent frames (the state section), plus the raw
//! table and proof-table slots (their own streamed sections).

use super::super::*;
use super::codec::{SectionIn, SectionOut, decode_vec, encode_vec};
use super::error::Error;
use super::frame::{get_frame, put_frame};
use std::io::{Read, Write};

fn put_opt_u32(out: &mut SectionOut<'_, '_, impl Write>, value: Option<u32>) -> Result<(), Error> {
    match value {
        Some(value) => {
            out.bool(true)?;
            out.u32(value)
        }
        None => out.bool(false),
    }
}

fn get_opt_u32(input: &mut SectionIn<'_, '_, impl Read>) -> Result<Option<u32>, Error> {
    if input.bool()? {
        Ok(Some(input.u32()?))
    } else {
        Ok(None)
    }
}

fn put_pair(
    out: &mut SectionOut<'_, '_, impl Write>,
    pair: Option<(u32, u32)>,
) -> Result<(), Error> {
    match pair {
        Some((a, b)) => {
            out.bool(true)?;
            out.u32(a)?;
            out.u32(b)
        }
        None => out.bool(false),
    }
}

fn get_pair(input: &mut SectionIn<'_, '_, impl Read>) -> Result<Option<(u32, u32)>, Error> {
    if input.bool()? {
        Ok(Some((input.u32()?, input.u32()?)))
    } else {
        Ok(None)
    }
}

fn put_u32s(out: &mut SectionOut<'_, '_, impl Write>, values: &[u32]) -> Result<(), Error> {
    out.u64(values.len() as u64)?;
    for &value in values {
        out.u32(value)?;
    }
    Ok(())
}

fn get_u32s(input: &mut SectionIn<'_, '_, impl Read>, max: usize) -> Result<Vec<u32>, Error> {
    let len = input.u64()?;
    if len > max as u64 {
        return Err(Error::format(
            "state vector",
            format!("length {len} too large"),
        ));
    }
    let mut values = Vec::with_capacity(len as usize);
    for _ in 0..len {
        values.push(input.u32()?);
    }
    Ok(values)
}

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// Encodes the state section's payload.
    pub(super) fn encode_state(&self) -> Result<Vec<u8>, Error> {
        encode_vec(|out| {
            out.u8(if self.attacker == Color::White { 0 } else { 1 })?;
            out.u64(self.path.len() as u64)?;
            for &hash in &self.path {
                out.u64(hash)?;
            }
            put_u32s(out, &self.attack_history)?;
            put_u32s(out, &self.defense_history)?;
            out.u64(self.line.len() as u64)?;
            for &hash in &self.line {
                out.u64(hash)?;
            }
            for &word in &self.repetitions {
                out.u64(word)?;
            }
            out.u64(self.budget.limit)?;
            out.u64(self.budget.eval_limit)?;
            match self.budget.most {
                Some(most) => {
                    out.bool(true)?;
                    out.u32(most)?;
                }
                None => out.bool(false)?,
            }
            out.bool(self.mates_kept())?;
            out.bool(self.full)?;
            out.u64(self.seed)?;
            put_opt_u32(out, self.iteration)?;
            out.bool(self.root_attacking)?;
            out.u64(self.nodes)?;
            out.u64(self.evals)?;
            out.u64(self.expansions)?;
            put_pair(out, self.root_numbers)?;
            put_pair(out, self.live_root)?;
            let guide = self.guide.save_state();
            out.u64(guide.len() as u64)?;
            out.raw(&guide)?;
            out.u64(self.frames.len() as u64)?;
            for frame in &self.frames {
                put_frame(out, frame)?;
            }
            Ok(())
        })
    }

    /// Decodes and applies the state section's payload.
    pub(super) fn decode_state(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let decoded = decode_vec(bytes, |input| {
            let attacker = match input.u8()? {
                0 => Color::White,
                1 => Color::Black,
                _ => return Err(Error::format("attacker", "must be white or black")),
            };
            let path_len = input.u64()?;
            if path_len > 1_000_000 {
                return Err(Error::format("path", "length too large"));
            }
            let mut path = Vec::with_capacity(path_len as usize);
            for _ in 0..path_len {
                path.push(input.u64()?);
            }
            let attack_history = get_u32s(input, 4096)?;
            let defense_history = get_u32s(input, 4096)?;
            let line_len = input.u64()?;
            if line_len > 1_000_000 {
                return Err(Error::format("line", "length too large"));
            }
            let mut line = Vec::with_capacity(line_len as usize);
            for _ in 0..line_len {
                line.push(input.u64()?);
            }
            let mut repetitions = [0u64; 16];
            for word in &mut repetitions {
                *word = input.u64()?;
            }
            let limit = input.u64()?;
            let eval_limit = input.u64()?;
            let most = if input.bool()? {
                Some(input.u32()?)
            } else {
                None
            };
            let mates_kept = input.bool()?;
            let full = input.bool()?;
            let seed = input.u64()?;
            let iteration = get_opt_u32(input)?;
            let root_attacking = input.bool()?;
            let nodes = input.u64()?;
            let evals = input.u64()?;
            let expansions = input.u64()?;
            let root_numbers = get_pair(input)?;
            let live_root = get_pair(input)?;
            let guide_len = input.u64()?;
            if guide_len > 1 << 24 {
                return Err(Error::format("guide state", "length too large"));
            }
            let guide = input.bytes(guide_len as usize)?;
            let frame_count = input.u64()?;
            if frame_count > 1_000_000 {
                return Err(Error::format("frames", "count too large"));
            }
            let mut frames = Vec::with_capacity(frame_count as usize);
            for _ in 0..frame_count {
                frames.push(get_frame(input)?);
            }
            if input.left() != 0 {
                return Err(Error::format("state section", "trailing bytes"));
            }
            Ok((
                attacker,
                path,
                attack_history,
                defense_history,
                line,
                repetitions,
                limit,
                eval_limit,
                most,
                mates_kept,
                full,
                seed,
                iteration,
                root_attacking,
                nodes,
                evals,
                expansions,
                root_numbers,
                live_root,
                guide,
                frames,
            ))
        })?;
        let (
            attacker,
            path,
            attack_history,
            defense_history,
            line,
            repetitions,
            limit,
            eval_limit,
            most,
            mates_kept,
            full,
            seed,
            iteration,
            root_attacking,
            nodes,
            evals,
            expansions,
            root_numbers,
            live_root,
            guide,
            frames,
        ) = decoded;
        if attack_history.len() != 7 * 64 || defense_history.len() != 7 * 64 {
            return Err(Error::format("history", "expected 448 entries"));
        }
        self.guide
            .load_state(&guide)
            .map_err(|error| Error::format("guide state", error.to_string()))?;
        self.attacker = attacker;
        self.path = path;
        self.attack_history = attack_history;
        self.defense_history = defense_history;
        self.line = line;
        self.repetitions = repetitions;
        self.budget.limit = limit;
        self.budget.eval_limit = eval_limit;
        self.budget.most = most;
        self.budget.stopped = false;
        self.store.mates_kept.store(mates_kept, Relaxed);
        self.full = full;
        self.seed = seed;
        self.guide.set_seed(seed);
        self.iteration = iteration;
        self.root_attacking = root_attacking;
        self.nodes = nodes;
        self.evals = evals;
        self.expansions = expansions;
        self.root_numbers = root_numbers;
        self.live_root = live_root;
        self.frames = frames;
        self.started = Instant::now();
        self.next_progress = self.started + self.progress_every;
        self.paused = false;
        self.resumable = true;
        self.resumable_started = true;
        self.interrupted = false;
        self.together = false;
        self.flushed_nodes = 0;
        self.flushed_evals = 0;
        self.flushed_expansions = 0;
        self.puts = 0;
        self.buffers.clear();
        Ok(())
    }
}

pub(super) fn table_shape(table: &Table) -> (usize, Vec<u64>, usize, bool, usize) {
    let (words, set, filtering) = table.snapshot_filter();
    (
        table.cluster_count(),
        words,
        set,
        filtering,
        table.snapshot_inserted(),
    )
}

pub(super) fn table_len(clusters: usize, words: usize) -> u64 {
    // cluster_count, set, filtering, inserted, words_len, words, slots.
    8 + 8 + 1 + 8 + 8 + words as u64 * 8 + clusters as u64 * 4 * 16
}

pub(super) fn write_table(
    out: &mut SectionOut<'_, '_, impl Write>,
    table: &Table,
    clusters: usize,
    words: &[u64],
    set: usize,
    filtering: bool,
    inserted: usize,
) -> Result<(), Error> {
    out.u64(clusters as u64)?;
    out.u64(set as u64)?;
    out.bool(filtering)?;
    out.u64(inserted as u64)?;
    out.u64(words.len() as u64)?;
    for &word in words {
        out.u64(word)?;
    }
    for cluster in 0..clusters {
        for slot in 0..4 {
            let (head, tail) = table.snapshot_slot(cluster, slot);
            out.u64(head)?;
            out.u64(tail)?;
        }
    }
    Ok(())
}

pub(super) fn read_table(
    input: &mut SectionIn<'_, '_, impl Read>,
    table: &Table,
) -> Result<(), Error> {
    let clusters = input.u64()? as usize;
    if clusters != table.cluster_count() {
        return Err(Error::format(
            "table shape",
            format!(
                "checkpoint has {clusters} clusters, this memory plan has {}",
                table.cluster_count()
            ),
        ));
    }
    let set = input.u64()? as usize;
    let filtering = match input.u8()? {
        0 => false,
        1 => true,
        _ => return Err(Error::format("table filter flag", "expected 0 or 1")),
    };
    let inserted = input.u64()? as usize;
    let word_len = input.u64()? as usize;
    if word_len > 1_000_000 {
        return Err(Error::format("table filter", "word count too large"));
    }
    let mut words = Vec::with_capacity(word_len);
    for _ in 0..word_len {
        words.push(input.u64()?);
    }
    for cluster in 0..clusters {
        for slot in 0..4 {
            let head = input.u64()?;
            let tail = input.u64()?;
            table.restore_slot(cluster, slot, head, tail);
        }
    }
    if !table.restore_filter(&words, set, filtering, inserted) {
        return Err(Error::format(
            "table filter shape",
            format!("word count {word_len} or set count {set} does not match"),
        ));
    }
    Ok(())
}

pub(super) fn proofs_shape(proofs: &Proofs) -> (usize, usize) {
    (proofs.slot_count(), proofs.snapshot_used())
}

pub(super) fn proofs_len(slots: usize) -> u64 {
    // slot_count, used, slots.
    8 + 8 + slots as u64 * 12
}

pub(super) fn write_proofs(
    out: &mut SectionOut<'_, '_, impl Write>,
    proofs: &Proofs,
    slots: usize,
    used: usize,
) -> Result<(), Error> {
    out.u64(slots as u64)?;
    out.u64(used as u64)?;
    for index in 0..slots {
        let (key, rest) = proofs.snapshot_slot(index);
        out.u64(key)?;
        out.u32(rest)?;
    }
    Ok(())
}

pub(super) fn read_proofs(
    input: &mut SectionIn<'_, '_, impl Read>,
    proofs: &Proofs,
) -> Result<(), Error> {
    let slots = input.u64()? as usize;
    if slots != proofs.slot_count() {
        return Err(Error::format(
            "proof table shape",
            format!(
                "checkpoint has {slots} slots, this memory plan has {}",
                proofs.slot_count()
            ),
        ));
    }
    let used = input.u64()? as usize;
    for index in 0..slots {
        let key = input.u64()?;
        let rest = input.u32()?;
        proofs.restore_slot(index, key, rest);
    }
    proofs.restore_used(used);
    Ok(())
}
