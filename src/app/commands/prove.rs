//! `prove FEN`: searches one position for a win and writes its proof.

mod db;

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use atomic_470m1::board::Position;
use atomic_470m1::proofs::{NoSink, ProofSink};
use atomic_470m1::{dfpn, format, position};

use crate::app::cli::ProveArgs;
use crate::app::commands::{config_value, print_line};
use crate::app::config::{self, ConfigFile};
use crate::app::data;
use crate::app::error::Error;
use crate::app::log::{self, Level, Logger};
use crate::app::values::Guide;
use crate::app::{Status, write};

/// The unbounded deadline an absent `--seconds` stands for.
const UNBOUNDED: Duration = Duration::from_secs(60 * 60 * 24 * 365);

pub(crate) fn run(file: &ConfigFile, args: &ProveArgs, log: Level) -> Result<Status, Error> {
    let config = config::prove(file, args, log);
    if config.grade && config.guide != Guide::Model {
        return Err(Error::Usage(
            "--grade needs --guide model, not --grade with another guide".into(),
        ));
    }
    if config.data_digest && !config.json {
        return Err(Error::Usage(
            "--data-digest needs --json: the digests are JSON fields".into(),
        ));
    }
    let threads = config.threads.0;
    // The proofs are counted per thread, as each keeps its own candidates.
    let needed = dfpn::proofs_needed(config.seconds.map(|s| s.0), None) * threads;
    // The guide is a type parameter of the search, not a value it branches on:
    // each arm monomorphises the same body. Only the learned guide takes a
    // memo from the proof share; the hand guide and the control keep the
    // historical split.
    match config.guide {
        Guide::Hand => {
            let memory = dfpn::split(config.memory.0, needed);
            prove_with(dfpn::Hand, &config, args, None, memory, 0)
        }
        Guide::None => {
            let memory = dfpn::split(config.memory.0, needed);
            prove_with(dfpn::NoGuide, &config, args, None, memory, 0)
        }
        Guide::Model => {
            let (model, network) = data::load(&config)?;
            // The digests are evidence, not search input: they are opt-in so
            // a timed run never pays the two SHA-256 passes over 69 MB. The
            // bench driver hashes the same files out of band, once per
            // session, and `env.json` records them.
            let digests = if config.json && config.data_digest {
                Some(data::digests(&config)?)
            } else {
                None
            };
            let memory = dfpn::plan(config.memory.0, needed, config.memo.map(|memo| memo.0));
            // Each thread's helper memo gets its share of the plan's memo.
            let memo_bytes = prev_power_of_two((memory.memo_mb << 20) / threads);
            let guide = dfpn::ModelGuide::new(model, network)
                .with_grade(config.grade)
                .with_memo_bytes(memo_bytes);
            prove_with(
                guide,
                &config,
                args,
                digests,
                (memory.table_mb, memory.proofs_mb),
                memory.memo_mb,
            )
        }
    }
}

/// The largest power of two not above `bytes`, or 0.
fn prev_power_of_two(bytes: usize) -> usize {
    if bytes == 0 {
        0
    } else {
        1 << (usize::BITS - 1 - bytes.leading_zeros())
    }
}

/// `run`'s body, for one guide: the search and the proof it writes.
fn prove_with<G: dfpn::Guide + Send>(
    guide: G,
    config: &config::ProveConfig,
    args: &ProveArgs,
    digests: Option<(String, String)>,
    memory: (usize, usize),
    plan_memo_mb: usize,
) -> Result<Status, Error> {
    let root = position(&args.fen).map_err(Error::Position)?;
    if let Some(path) = &config.proofs {
        write::check_target(path)?;
    }
    let database = match &config.db {
        Some(path) => {
            write::check_target(path)?;
            Some(db::Db::open(path)?)
        }
        None => None,
    };
    let started = Instant::now();
    let deadline = match config.seconds {
        Some(seconds) => started
            .checked_add(
                Duration::try_from_secs_f64(seconds.0)
                    .map_err(|_| Error::Usage(format!("--seconds is too large: {}", seconds.0)))?,
            )
            .ok_or_else(|| Error::Usage(format!("--seconds is too large: {}", seconds.0)))?,
        None => started + UNBOUNDED,
    };
    let mut logger = Logger::new(config.log, "prove");
    if let Some(note) = &config.threads_note {
        logger.debug(&format!(
            "threads: 1, the available cores are unknown: {note}"
        ));
    }
    logger.debug(&format!("searching {}", args.fen));
    if let Some(database) = &database {
        database.root_lookup(root.hash(), root.halfmoves());
    }
    match database {
        Some(database) => {
            let sink = database.sink();
            run_search(
                guide,
                config,
                &root,
                digests,
                memory,
                plan_memo_mb,
                config.threads.0,
                started,
                deadline,
                &mut logger,
                sink,
                Some(&database),
            )
        }
        None => run_search(
            guide,
            config,
            &root,
            digests,
            memory,
            plan_memo_mb,
            config.threads.0,
            started,
            deadline,
            &mut logger,
            NoSink,
            None,
        ),
    }
}

/// One search body for the no-database and database sink types.
#[allow(clippy::too_many_arguments)]
fn run_search<G: dfpn::Guide + Send, S: ProofSink + Clone>(
    guide: G,
    config: &config::ProveConfig,
    root: &Position,
    digests: Option<(String, String)>,
    (table, proof_mb): (usize, usize),
    plan_memo_mb: usize,
    threads: usize,
    started: Instant,
    deadline: Instant,
    logger: &mut Logger,
    sink: S,
    database: Option<&db::Db>,
) -> Result<Status, Error> {
    let shown = config_value(config)?;
    let grade = guide.grades();
    let mut search = dfpn::Dfpn::try_with_sink(
        root,
        guide,
        deadline,
        (table, proof_mb),
        &mut *logger,
        threads,
        sink,
    )
    .map_err(Error::Memory)?;
    search.set_seed(config.seed);
    if let Some(evals) = config.evals {
        search.set_eval_limit(evals.0);
    }
    let moves = search.solve(root);
    let elapsed = started.elapsed().as_millis() as u64;
    let drained = match database {
        Some(database) => Some(database.drain()?),
        None => None,
    };
    let mut written = None;
    if let (Some(_), Some(path)) = (moves, &config.proofs) {
        let (header, bytes) = format::encode(root, root.turn(), |pos| {
            let key = (pos.hash(), pos.halfmoves());
            search.winning_move(pos, &key)
        })
        .map_err(Error::Proof)?;
        write::atomic(path, &bytes).map_err(|source| Error::Write {
            path: path.clone(),
            source,
        })?;
        written = Some(header);
    }
    let db_value = match (database, drained) {
        (Some(database), Some(drained)) => database.counts(drained).to_json(),
        _ => Value::Null,
    };
    let mate = written.as_ref().map_or(moves, |header| Some(header.moves));
    let mut result = json!({
        "found": moves.is_some(),
        "mate": mate,
        "nodes": search.nodes,
        "child_evals": search.evals,
        "expansions": search.expansions,
        "ms": elapsed,
        "guide": config.guide,
        "grade": grade,
        "seed": config.seed,
        "config": shown,
        "db": db_value,
    });
    if let Some(header) = &written {
        result["proof_moves"] = json!(header.positions);
        result["proof_path"] = json!(config.proofs);
    }
    if let Some((model, network)) = digests {
        result["model_sha256"] = json!(model);
        result["network_sha256"] = json!(network);
    }
    if let Some((proof, disproof)) = search.root_numbers
        && moves.is_none()
    {
        result["root"] = json!([proof, disproof]);
        if disproof == 0 {
            result["refuted"] = json!(true);
        }
    }
    if search.proofs_full() && moves.is_none() {
        result["error"] = json!("the proofs filled their memory: give more --memory");
    }
    let (nodes, evals, root_numbers) = (search.nodes, search.evals, search.root_numbers);
    let memo = search.memo_stats();
    drop(search);
    // `memo_mb` reports the plan's share regardless of threads; the
    // counters stay thread 0's own.
    let (memo_hits, memo_lookups) = memo.map_or((0, 0), |stats| (stats.hits, stats.lookups));
    result["memo_mb"] = json!(plan_memo_mb);
    result["memo_hits"] = json!(memo_hits);
    result["memo_lookups"] = json!(memo_lookups);
    logger.info(&log::summary_message(mate, nodes, evals));
    logger.debug(&log::root_message(root_numbers));
    if config.json {
        print_line(&result.to_string())?;
    } else {
        print_line(&format!("config: {}", text_config(&result["config"])))?;
        if moves.is_some() {
            print_line(&format!(
                "win in {} attacker moves, {} nodes, {} ms",
                mate.unwrap_or(0),
                nodes,
                elapsed
            ))?;
        } else if result.get("refuted").and_then(Value::as_bool) == Some(true) {
            print_line(&format!(
                "no win: refuted after {} nodes, {} ms",
                nodes, elapsed
            ))?;
        } else {
            print_line(&format!(
                "no win found after {} nodes, {} ms",
                nodes, elapsed
            ))?;
        }
    }
    Ok(Status::Ok)
}

/// `k=v` pairs in the config's key order: null is `none`, strings raw.
fn text_config(config: &Value) -> String {
    let mut pairs = Vec::new();
    if let Some(map) = config.as_object() {
        for (key, value) in map {
            if key == "db" && value.is_null() {
                continue;
            }
            let shown = match value {
                Value::Null => "none".to_owned(),
                Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            pairs.push(format!("{key}={shown}"));
        }
    }
    pairs.join(" ")
}
