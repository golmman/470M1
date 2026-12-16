//! `db` command configuration: the `[db.<subcommand>]` tables, the typed
//! attacker value and the resolved effective configs printed with `--json`.

use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::app::cli::{DbCompactArgs, DbExportArgs, DbStatsArgs, DbVerifyArgs};
use crate::app::error::Error;
use crate::app::log::Level;
use crate::app::values::ValueError;

/// The `[db]` table: one optional table per subcommand, keys as the flags
/// with `_` for `-`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DbTable {
    stats: Option<DbSimpleTable>,
    verify: Option<DbSimpleTable>,
    export: Option<DbExportTable>,
    compact: Option<DbSimpleTable>,
}

/// `[db.stats]`, `[db.verify]` and `[db.compact]`: only `json`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DbSimpleTable {
    json: Option<bool>,
}

/// `[db.export]`: `json`, `proofs` and `attacker`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DbExportTable {
    json: Option<bool>,
    proofs: Option<PathBuf>,
    attacker: Option<Attacker>,
}

/// The side an export proves the win for, when it is not the side to move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Attacker {
    White,
    Black,
}

impl Attacker {
    pub(crate) fn color(self) -> atomic_470m1::board::Color {
        match self {
            Attacker::White => atomic_470m1::board::Color::White,
            Attacker::Black => atomic_470m1::board::Color::Black,
        }
    }
}

impl TryFrom<String> for Attacker {
    type Error = ValueError;
    fn try_from(name: String) -> Result<Self, ValueError> {
        match name.as_str() {
            "white" => Ok(Attacker::White),
            "black" => Ok(Attacker::Black),
            _ => Err(ValueError(format!("is white or black, not {name}"))),
        }
    }
}

impl FromStr for Attacker {
    type Err = ValueError;
    fn from_str(value: &str) -> Result<Self, ValueError> {
        Attacker::try_from(value.to_owned())
    }
}

impl<'de> Deserialize<'de> for Attacker {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Attacker::try_from(raw).map_err(serde::de::Error::custom)
    }
}

impl Serialize for Attacker {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(match self {
            Attacker::White => "white",
            Attacker::Black => "black",
        })
    }
}

impl fmt::Display for Attacker {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        out.write_str(match self {
            Attacker::White => "white",
            Attacker::Black => "black",
        })
    }
}

/// The effective config shared by `stats`, `verify` and `compact`.
#[derive(Serialize)]
pub(crate) struct DbConfig {
    pub(crate) json: bool,
    pub(crate) log: Level,
    pub(crate) path: PathBuf,
}

/// The effective config of `db export`; `proofs` is resolved and required.
#[derive(Serialize)]
pub(crate) struct DbExportConfig {
    pub(crate) json: bool,
    pub(crate) log: Level,
    pub(crate) path: PathBuf,
    pub(crate) proofs: PathBuf,
    pub(crate) attacker: Option<Attacker>,
}

/// flag.or(file).unwrap_or(default) for the simple subcommands' `json`.
fn simple(table: Option<&DbSimpleTable>, path: &Path, flag: bool, log: Level) -> DbConfig {
    DbConfig {
        json: flag || table.and_then(|t| t.json).unwrap_or(false),
        log,
        path: path.to_path_buf(),
    }
}

pub(crate) fn stats(table: Option<&DbTable>, args: &DbStatsArgs, log: Level) -> DbConfig {
    simple(
        table.and_then(|t| t.stats.as_ref()),
        &args.path,
        args.json,
        log,
    )
}

pub(crate) fn verify(table: Option<&DbTable>, args: &DbVerifyArgs, log: Level) -> DbConfig {
    simple(
        table.and_then(|t| t.verify.as_ref()),
        &args.path,
        args.json,
        log,
    )
}

pub(crate) fn compact(table: Option<&DbTable>, args: &DbCompactArgs, log: Level) -> DbConfig {
    simple(
        table.and_then(|t| t.compact.as_ref()),
        &args.path,
        args.json,
        log,
    )
}

/// Resolves `db export`; a missing `--proofs` after the file is a usage error.
pub(crate) fn export(
    table: Option<&DbTable>,
    args: &DbExportArgs,
    log: Level,
) -> Result<DbExportConfig, Error> {
    let table = table.and_then(|t| t.export.as_ref());
    let proofs = args.proofs.clone().or(table.and_then(|t| t.proofs.clone()));
    let Some(proofs) = proofs else {
        return Err(Error::Usage("db export needs --proofs OUT".into()));
    };
    Ok(DbExportConfig {
        json: args.json || table.and_then(|t| t.json).unwrap_or(false),
        log,
        path: args.path.clone(),
        proofs,
        attacker: args.attacker.or(table.and_then(|t| t.attacker)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attacker_parses_white_and_black_only() {
        assert_eq!("white".parse(), Ok(Attacker::White));
        assert_eq!("black".parse(), Ok(Attacker::Black));
        assert!("White".parse::<Attacker>().is_err());
        assert!("red".parse::<Attacker>().is_err());
    }
}
