//! run_stats: `ccwuji stats [--zone <zone>]`, the read-only verb that counts how often requests needed paths outside
//! their own. run_stats_tests covers the --actor and --key refusal, made before any read; stats_zone_arg_tests,
//! count_need_stats_tests and stats_report_tests cover its other decisions, and the integration test
//! crates/cli/tests/status_need_runs/stats_tests.rs covers it whole: real widenings counted with and without --zone,
//! plain and --json, an unknown zone refused, an unreadable needs line reported last, and nothing written.

use std::path::Path;

use gitio::Git;
use oplog::{read_marked_log, OpRecord};

use super::{count_need_stats, stats_report, stats_zone_arg};
use crate::args::{usage_report, UsageError};
use crate::context::{repository_error, repository_report};
use crate::folder::unknown_zone_report;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

/// --actor or --key is stats' usage, exit 2, before anything is read (SPEC-cli 05: stats is not log, which filters
/// by them; --actor is named when both are given). Then --zone (a bad line is stats' usage, exit 2); a zone the
/// config does not name is the unknown-zone refusal (exit 3). Then the repository's common dir from `cwd` (no
/// repository: repository_report), the op log and the needs log (unreadable: failure_report), and reports the counts
/// for that zone, or for every config zone in name order. No lock, no op, writes nothing.
pub fn run_stats(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    if let Some(flag) = match (&args.actor, &args.key) {
        (Some(_), _) => Some("--actor"),
        (None, Some(_)) => Some("--key"),
        (None, None) => None,
    } {
        let reason = format!("stats takes no {flag}: it counts every request (log filters by {flag})");
        return usage_report(&UsageError { verb: Some("stats".to_string()), reason, json: args.json });
    }
    let zone = match stats_zone_arg(&args.rest) {
        Ok(zone) => zone,
        Err(reason) => return usage_report(&UsageError { verb: Some("stats".to_string()), reason, json: args.json }),
    };
    let Some(config) = &context.config else {
        return failure_report("stats", "no config for a verb that needs it; the shell loads it before stats runs");
    };
    let zones: Vec<String> = match zone {
        Some(zone) if !config.zones.contains_key(&zone) => {
            return Report { verb: "stats".to_string(), ..unknown_zone_report(&zone, config) };
        }
        Some(zone) => vec![zone],
        None => config.zones.keys().cloned().collect(),
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report("stats", &repository_error(cwd, error)),
    };
    let ops: Vec<OpRecord> = match read_marked_log(&common) {
        Ok(log) => log.records.into_iter().map(|marked| marked.record).collect(),
        Err(error) => return failure_report("stats", &error.to_string()),
    };
    match folders::need_records(&git) {
        Ok(needs) => stats_report(&count_need_stats(&ops, &needs, &zones)),
        Err(error) => failure_report("stats", &error.to_string()),
    }
}
