//! `db stats`, `db verify` and `db compact`: read-only inspection and the
//! deterministic compact rewrite.

use serde_json::json;

use atomic_470m1::store::Store;

use crate::app::commands::{config_value, print_line};
use crate::app::dbconfig::DbConfig;
use crate::app::error::Error;

use super::check_existing;

fn range(min: Option<u32>, max: Option<u32>) -> String {
    match (min, max) {
        (Some(min), Some(max)) => format!("{min}..{max}"),
        _ => "none".into(),
    }
}

pub(super) fn stats(config: &DbConfig) -> Result<(), Error> {
    check_existing(&config.path)?;
    let store = Store::open(&config.path).map_err(Error::Store)?;
    let stats = store.stats();
    let text = format!(
        "proofdb {}: version={} entries={} records={} dead_records={} live_keys={} \
         frames={} bytes={} length={} limit={} any={} health=ok ignored_tail_bytes={}",
        config.path.display(),
        stats.version,
        stats.entries,
        stats.records,
        stats.dead_records,
        stats.live_keys,
        stats.frames,
        stats.bytes,
        range(stats.length_min, stats.length_max),
        range(stats.limit_min, stats.limit_max),
        stats.any,
        stats.ignored_tail_bytes,
    );
    let result = json!({
        "version": stats.version,
        "entries": stats.entries,
        "records": stats.records,
        "dead_records": stats.dead_records,
        "live_keys": stats.live_keys,
        "frames": stats.frames,
        "bytes": stats.bytes,
        "length": {"min": stats.length_min, "max": stats.length_max},
        "limit": {"min": stats.limit_min, "max": stats.limit_max, "any": stats.any},
        "health": {"status": "ok", "ignored_tail_bytes": stats.ignored_tail_bytes},
        "config": config_value(config)?,
    });
    if config.json {
        print_line(&result.to_string())
    } else {
        print_line(&text)
    }
}

pub(super) fn verify(config: &DbConfig) -> Result<(), Error> {
    check_existing(&config.path)?;
    let store = Store::open(&config.path).map_err(Error::Store)?;
    let stats = store.stats();
    let text = format!(
        "proofdb {}: ok version={} entries={} records={} frames={} bytes={} \
         ignored_tail_bytes={}",
        config.path.display(),
        stats.version,
        stats.entries,
        stats.records,
        stats.frames,
        stats.bytes,
        stats.ignored_tail_bytes,
    );
    let result = json!({
        "ok": true,
        "version": stats.version,
        "entries": stats.entries,
        "records": stats.records,
        "frames": stats.frames,
        "bytes": stats.bytes,
        "ignored_tail_bytes": stats.ignored_tail_bytes,
        "checks": {
            "magic": true,
            "version": true,
            "frames": true,
            "records": true,
            "checksums": true,
        },
        "config": config_value(config)?,
    });
    if config.json {
        print_line(&result.to_string())
    } else {
        print_line(&text)
    }
}

pub(super) fn compact(config: &DbConfig) -> Result<(), Error> {
    check_existing(&config.path)?;
    let mut store = Store::open(&config.path).map_err(Error::Store)?;
    let report = store.compact().map_err(Error::Store)?;
    let text = format!(
        "compacted {}: entries={} records_before={} records_after={} dead_dropped={} \
         bytes_before={} bytes_after={}",
        config.path.display(),
        report.entries,
        report.records_before,
        report.records_after,
        report.dead_dropped,
        report.bytes_before,
        report.bytes_after,
    );
    let result = json!({
        "compacted": true,
        "entries": report.entries,
        "records_before": report.records_before,
        "records_after": report.records_after,
        "dead_dropped": report.dead_dropped,
        "bytes_before": report.bytes_before,
        "bytes_after": report.bytes_after,
        "config": config_value(config)?,
    });
    if config.json {
        print_line(&result.to_string())
    } else {
        print_line(&text)
    }
}
