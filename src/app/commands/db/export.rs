//! `db export PATH FEN --proofs OUT`: walks the read-only store through
//! `format::encode_source` and writes the proof atomically.

use std::collections::HashSet;

use serde_json::json;

use atomic_470m1::board::{Move, Position};
use atomic_470m1::format::{self, ProofSource};
use atomic_470m1::store::Store;
use atomic_470m1::{position, types};

use crate::app::commands::{config_value, print_line};
use crate::app::dbconfig::DbExportConfig;
use crate::app::error::Error;
use crate::app::write;

use super::check_existing;

type FactId = (u64, u32, u32, u16);

/// The read-only proof source over a loaded store; it counts distinct facts
/// returned by `Store::get`.
struct Source<'a> {
    store: &'a Store,
    used: &'a mut HashSet<FactId>,
}

impl ProofSource for Source<'_> {
    fn winning_move(&mut self, pos: &Position) -> Option<Move> {
        let key = pos.hash();
        let fact = self.store.get(key, pos.halfmoves())?;
        self.used
            .insert((key, fact.length, fact.limit, fact.m.map_or(0, Move::bits)));
        fact.m
    }
}

pub(super) fn run(config: &DbExportConfig, fen: &str) -> Result<(), Error> {
    let root = position(fen).map_err(Error::Position)?;
    write::check_target(&config.proofs)?;
    check_existing(&config.path)?;
    let store = Store::open(&config.path).map_err(Error::Store)?;
    let attacker = match config.attacker {
        Some(attacker) => attacker.color(),
        None => root.turn(),
    };
    let mut used = HashSet::new();
    let (header, bytes) = {
        let source = Source {
            store: &store,
            used: &mut used,
        };
        format::encode_source(&root, attacker, source).map_err(Error::Proof)?
    };
    let entries_used = used.len() as u64;
    write::atomic(&config.proofs, &bytes).map_err(|source| Error::Write {
        path: config.proofs.clone(),
        source,
    })?;
    let path = config.proofs.display().to_string();
    let attacker_name = header.attacker.map(types::color_name);
    let text = format!(
        "wrote {}: root={} attacker={} tablebases={} moves={} positions={} entries_used={}",
        path,
        header.root,
        types::color_name(attacker),
        header.tablebases,
        header.moves,
        header.positions,
        entries_used,
    );
    let result = json!({
        "written": true,
        "path": path,
        "header": {
            "root": header.root,
            "attacker": attacker_name,
            "tablebases": header.tablebases,
            "moves": header.moves,
            "positions": header.positions,
        },
        "entries_used": entries_used,
        "config": config_value(config)?,
    });
    if config.json {
        print_line(&result.to_string())
    } else {
        print_line(&text)
    }
}
