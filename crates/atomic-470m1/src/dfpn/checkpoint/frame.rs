//! Explicit descent frames: one `mid` call's position, limits, scored
//! children and loop continuation, encoded for a checkpoint.

use std::io::{Read, Write};

use super::super::{Child, Numbers, Value};
use super::codec::{SectionIn, SectionOut};
use super::error::Error;
use crate::board::{Move, Position};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Stage {
    /// Before the lookup and wall tick of a new frame.
    Prelude = 0,
    /// After the prelude's tick, before the expansion's counters.
    AfterTick = 1,
    /// In the children-combining loop.
    Loop = 2,
    /// Waiting for a child frame's value.
    AwaitingChild = 3,
}

pub(crate) struct Frame {
    pub(super) stage: Stage,
    pub(super) pos: Position,
    pub(super) proof_limit: u32,
    pub(super) disproof_limit: u32,
    pub(super) start: u64,
    pub(super) hash: u64,
    pub(super) counter: u32,
    pub(super) remaining: u32,
    pub(super) key: u64,
    pub(super) known: Option<Value>,
    pub(super) attacking: bool,
    pub(super) level: usize,
    pub(super) depth: u32,
    pub(super) step: Option<f32>,
    pub(super) in_check: bool,
    pub(super) children: Vec<Child>,
    pub(super) opened: Option<usize>,
    pub(super) read: u64,
    pub(super) best: usize,
    pub(super) next: Option<Position>,
    pub(super) child_proof: u32,
    pub(super) child_disproof: u32,
}

impl Frame {
    pub(super) fn new(pos: Position, proof_limit: u32, disproof_limit: u32) -> Frame {
        Frame {
            stage: Stage::Prelude,
            pos,
            proof_limit,
            disproof_limit,
            start: 0,
            hash: 0,
            counter: 0,
            remaining: 0,
            key: 0,
            known: None,
            attacking: false,
            level: 0,
            depth: 0,
            step: None,
            in_check: false,
            children: Vec::new(),
            opened: None,
            read: 0,
            best: 0,
            next: None,
            child_proof: 0,
            child_disproof: 0,
        }
    }
}

fn put_value(out: &mut SectionOut<'_, '_, impl Write>, value: Value) -> Result<(), Error> {
    out.u32(value.numbers.proof)?;
    out.u32(value.numbers.disproof)?;
    out.u32(value.cycle)?;
    out.bool(value.fifty)
}

fn get_value(input: &mut SectionIn<'_, '_, impl Read>) -> Result<Value, Error> {
    Ok(Value {
        numbers: Numbers {
            proof: input.u32()?,
            disproof: input.u32()?,
        },
        cycle: input.u32()?,
        fifty: input.bool()?,
    })
}

fn put_child(out: &mut SectionOut<'_, '_, impl Write>, child: &Child) -> Result<(), Error> {
    out.u32(u32::from(child.m.bits()))?;
    out.u64(child.hash)?;
    out.u32(child.counter)?;
    put_value(out, child.value)?;
    out.bool(child.exploded)?;
    out.bool(child.winning)?;
    out.u32(child.score)?;
    out.bool(child.simulated)?;
    out.bool(child.fresh)?;
    out.bool(child.group)
}

fn get_child(input: &mut SectionIn<'_, '_, impl Read>) -> Result<Child, Error> {
    let bits = u16::try_from(input.u32()?)
        .map_err(|_| Error::format("child move", "move bits out of range"))?;
    Ok(Child {
        m: Move::from_bits(bits),
        hash: input.u64()?,
        counter: input.u32()?,
        value: get_value(input)?,
        exploded: input.bool()?,
        winning: input.bool()?,
        score: input.u32()?,
        simulated: input.bool()?,
        fresh: input.bool()?,
        group: input.bool()?,
    })
}

fn put_opt_pos(
    out: &mut SectionOut<'_, '_, impl Write>,
    pos: &Option<Position>,
) -> Result<(), Error> {
    match pos {
        Some(pos) => {
            out.bool(true)?;
            out.string(&pos.to_fen())
        }
        None => out.bool(false),
    }
}

fn get_opt_pos(input: &mut SectionIn<'_, '_, impl Read>) -> Result<Option<Position>, Error> {
    if input.bool()? {
        let fen = input.string()?;
        Position::from_fen(&fen)
            .map(Some)
            .map_err(|error| Error::format("frame position", error.to_string()))
    } else {
        Ok(None)
    }
}

pub(super) fn put_frame(
    out: &mut SectionOut<'_, '_, impl Write>,
    frame: &Frame,
) -> Result<(), Error> {
    out.u8(frame.stage as u8)?;
    out.string(&frame.pos.to_fen())?;
    out.u32(frame.proof_limit)?;
    out.u32(frame.disproof_limit)?;
    out.u64(frame.start)?;
    out.u64(frame.hash)?;
    out.u32(frame.counter)?;
    out.u32(frame.remaining)?;
    out.u64(frame.key)?;
    match frame.known {
        Some(value) => {
            out.bool(true)?;
            put_value(out, value)?;
        }
        None => out.bool(false)?,
    }
    out.bool(frame.attacking)?;
    out.u64(frame.level as u64)?;
    out.u32(frame.depth)?;
    match frame.step {
        Some(step) => {
            out.bool(true)?;
            out.u32(step.to_bits())?;
        }
        None => out.bool(false)?,
    }
    out.bool(frame.in_check)?;
    out.u64(frame.children.len() as u64)?;
    for child in &frame.children {
        put_child(out, child)?;
    }
    match frame.opened {
        Some(opened) => {
            out.bool(true)?;
            out.u64(opened as u64)?;
        }
        None => out.bool(false)?,
    }
    out.u64(frame.read)?;
    out.u64(frame.best as u64)?;
    put_opt_pos(out, &frame.next)?;
    out.u32(frame.child_proof)?;
    out.u32(frame.child_disproof)
}

pub(super) fn get_frame(input: &mut SectionIn<'_, '_, impl Read>) -> Result<Frame, Error> {
    let stage = match input.u8()? {
        0 => Stage::Prelude,
        1 => Stage::AfterTick,
        2 => Stage::Loop,
        3 => Stage::AwaitingChild,
        other => return Err(Error::format("frame stage", format!("unknown {other}"))),
    };
    let fen = input.string()?;
    let pos = Position::from_fen(&fen)
        .map_err(|error| Error::format("frame position", error.to_string()))?;
    let proof_limit = input.u32()?;
    let disproof_limit = input.u32()?;
    let start = input.u64()?;
    let hash = input.u64()?;
    let counter = input.u32()?;
    let remaining = input.u32()?;
    let key = input.u64()?;
    let known = if input.bool()? {
        Some(get_value(input)?)
    } else {
        None
    };
    let attacking = input.bool()?;
    let level = usize::try_from(input.u64()?)
        .map_err(|_| Error::format("frame level", "level out of range"))?;
    let depth = input.u32()?;
    let step = if input.bool()? {
        Some(f32::from_bits(input.u32()?))
    } else {
        None
    };
    let in_check = input.bool()?;
    let count = input.u64()?;
    if count > 1_000_000 {
        return Err(Error::format("frame children", "count too large"));
    }
    let mut children = Vec::with_capacity(count as usize);
    for _ in 0..count {
        children.push(get_child(input)?);
    }
    let opened = if input.bool()? {
        Some(
            usize::try_from(input.u64()?)
                .map_err(|_| Error::format("frame opened", "index out of range"))?,
        )
    } else {
        None
    };
    let read = input.u64()?;
    let best = usize::try_from(input.u64()?)
        .map_err(|_| Error::format("frame best", "index out of range"))?;
    let next = get_opt_pos(input)?;
    let child_proof = input.u32()?;
    let child_disproof = input.u32()?;
    Ok(Frame {
        stage,
        pos,
        proof_limit,
        disproof_limit,
        start,
        hash,
        counter,
        remaining,
        key,
        known,
        attacking,
        level,
        depth,
        step,
        in_check,
        children,
        opened,
        read,
        best,
        next,
        child_proof,
        child_disproof,
    })
}
