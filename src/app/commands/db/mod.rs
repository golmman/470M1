//! `db stats|verify|export|compact`: inspect, scan, export and compact a
//! proof database, all through the read-only store except `compact`.

mod export;
mod maintenance;

use std::fs;
use std::io;
use std::path::Path;

use crate::app::Status;
use crate::app::cli::{DbArgs, DbCommand};
use crate::app::config::ConfigFile;
use crate::app::dbconfig;
use crate::app::error::Error;
use crate::app::log::Level;

pub(crate) fn run(file: &ConfigFile, args: &DbArgs, log: Level) -> Result<Status, Error> {
    match &args.command {
        DbCommand::Stats(sub) => {
            let config = dbconfig::stats(file.db.as_ref(), sub, log);
            maintenance::stats(&config)?;
        }
        DbCommand::Verify(sub) => {
            let config = dbconfig::verify(file.db.as_ref(), sub, log);
            maintenance::verify(&config)?;
        }
        DbCommand::Compact(sub) => {
            let config = dbconfig::compact(file.db.as_ref(), sub, log);
            maintenance::compact(&config)?;
        }
        DbCommand::Export(sub) => {
            let config = dbconfig::export(file.db.as_ref(), sub, log)?;
            export::run(&config, &sub.fen)?;
        }
    }
    Ok(Status::Ok)
}

/// Refuses a `db` path that is missing or not a regular file (exit 2),
/// before any store work; an unreadable path lets `Store::open` report its
/// typed I/O error with offset, cause and remedy (exit 3).
fn check_existing(path: &Path) -> Result<(), Error> {
    match fs::metadata(path) {
        Ok(meta) if meta.is_file() => Ok(()),
        Ok(_) => Err(Error::DbPath {
            path: path.to_owned(),
            reason: "is not a regular file: name an existing database file".into(),
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(Error::DbPath {
            path: path.to_owned(),
            reason: "does not exist: create it with `prove --db PATH` or name an existing \
                     database file"
                .into(),
        }),
        Err(_) => Ok(()),
    }
}
