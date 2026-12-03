//! run_guard_hook: `ccwuji guard-hook <name>`, the verb the guard's git hooks run by the binary's name `ccwuji`.
//! No unit test: every decision that reads the repository runs land, oplog and gitio for real.
//! guard_hook_from_args_tests and guard_hook_report_tests cover the words it reads and the reports it gives;
//! decide_with_intent_tests covers when the facts are read and the verdicts on them.
//! Integration tests in crates/cli/tests/guard_runs/run_guard_hook_tests.rs: hook input on stdin that is not UTF-8
//! is refused (exit 3), with nothing moved; with the op log unreadable, a reference-transaction committed or aborted
//! is let through (exit 0, nothing printed) and a prepared one fails on the op log (exit 5).
//! The integration tests in crates/cli/tests/guard_runs/guard.rs cover, with the built binary run by the hooks (the
//! fixture installs them with land::guard_install, the code under `ccwuji guard install`) in a throwaway repository,
//! git run with GIT_CONFIG_GLOBAL=/dev/null and GIT_CONFIG_NOSYSTEM=1:
//! - an allowed move prints nothing on stdout or stderr, exit 0, also with --json;
//! - update-ref, commit and push against integration and origin are refused, with nothing moved;
//! - WUJI_OP naming no open intent is refused;
//! - apply_protected and publish's push pass;
//! - unguarded refs move freely;
//! - a push by the guarded remote's URL is refused like a push by its name, a push to another remote is allowed,
//!   and with the remote's URLs unreadable a push under another name is refused;
//! - with the hooks present and guard.json missing, a move fails closed with exit 2, outcome "no-guard-config";
//! - a guard.json that is not a guard config fails closed with exit 2, outcome "bad-config", naming the file.
//! guard_runs/guard_evidence.rs: an update-ref moving or deleting a refs/wuji/evidence/ ref refused, evidence add
//! passing; an origin move under an open intent refused without the publish evidence or a rule, allowed with it.
//! To write: a config that cannot be decoded refusing a read hook run, exit 2 "bad-config", naming the file.

use std::io::Read;
use std::path::Path;

use gitio::Git;
use land::{read_guard_config, read_guard_evidence, EvidenceRule, GuardError, GuardHook, GuardVerdict, LandRefs};
use oplog::{open_intent, RefMove, WUJI_OP_ENV};

use super::{decide_with_intent, guard_hook_from_args, guard_hook_report, GuardFacts};
use crate::args::{usage_report, UsageError};
use crate::config::{config_path, read_config};
use crate::report::{failure_report, ExitCode, Report};
use crate::shell::{config_refusal, ShellContext};

const VERB: &str = "guard-hook";
const INSTALLER: &str = "the harness that installs the guard";

/// Reads guard.json under the common dir of the repository at `cwd`; then the hook's words (after guard.json, because a
/// pre-push needs guard.json's remote for its push URLs); then the hook's input from stdin; then, only when the
/// guard reads this hook's input (decide_with_intent), the facts (read_facts); and reports
/// land::guard_decide_with_evidence's verdict (an allow's report is exit Done with nothing in it, and the binary
/// prints none of it).
/// A guard.json that is missing or is not a guard config is usage or configuration (exit 2), and input that cannot be
/// read is refused (exit 3): either way the guard cannot check the move, so it fails closed. Words it cannot read are
/// usage (exit 2); a config that cannot be read or decoded, when it is read, is config_refusal (exit 2 "bad-config",
/// naming the file); git failing, or the op log failing when it is read, is failure_report (exit 5). Takes no lock
/// and moves nothing.
pub fn run_guard_hook(context: &ShellContext, cwd: &Path) -> Report {
    decide(context, cwd).unwrap_or_else(|report| report)
}

fn decide(context: &ShellContext, cwd: &Path) -> Result<Report, Report> {
    let git = Git::new(cwd);
    let common = git.common_dir().map_err(|error| failure_report(VERB, &error.to_string()))?;
    let refs = read_refs(&git, &common)?;
    let hook = hook(context, &git, &refs)?;
    let input = read_input()?;
    decide_with_intent(&hook, &input, &refs, || read_facts(&git, &common, &hook, &input, &refs))
        .map(|verdict| guard_hook_report(&verdict))
}

/// The open intent's moves, the config's rule and land::read_guard_evidence's facts (its error: failure_report).
fn read_facts(git: &Git, common: &Path, hook: &GuardHook, input: &str, refs: &LandRefs) -> Result<GuardFacts, Report> {
    let moves = open_moves(common)?;
    let rule = read_rule(common)?;
    let evidence =
        read_guard_evidence(git, hook, input, refs).map_err(|error| failure_report(VERB, &error.to_string()))?;
    Ok(GuardFacts { moves, rule, evidence })
}

/// The config's evidence rule. No config is no rule, which the guard refuses for a forward move of the origin
/// branch, so it fails closed; a config that cannot be read or decoded is config_refusal, naming the file.
fn read_rule(common: &Path) -> Result<Option<EvidenceRule>, Report> {
    match read_config(common) {
        Ok(config) => Ok(config.and_then(|config| config.evidence)),
        Err(error) => Err(config_refusal(VERB, &error, &config_path(common))),
    }
}

/// The hook's words; words it cannot read are usage (exit 2), with the verb's usage line as next.
fn hook(context: &ShellContext, git: &Git, refs: &LandRefs) -> Result<GuardHook, Report> {
    guard_hook_from_args(&context.args.rest, || git.remote_push_urls(&refs.remote).ok()).map_err(|reason| Report {
        next: context.args.verb.usage.to_string(),
        ..usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: context.args.json })
    })
}

/// The moves of the open intent WUJI_OP names; None when it is unset or not unicode.
fn open_moves(common: &Path) -> Result<Option<Vec<RefMove>>, Report> {
    match std::env::var(WUJI_OP_ENV) {
        Ok(op) => open_intent(common, &op).map_err(|error| failure_report(VERB, &error.to_string())),
        Err(_) => Ok(None),
    }
}

/// All of stdin as UTF-8 text; a read error or bytes that are not UTF-8 are refused, with next: repeat the git
/// command, then `ccwuji guard install --actor <name>` if it fails again.
fn read_input() -> Result<String, Report> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())
        .and_then(|_| String::from_utf8(bytes).map_err(|error| format!("it is not UTF-8: {error}")))
        .map_err(|why| {
            refuse(
                format!("the guard cannot read the hook's input ({why}), so it fails closed"),
                "repeat the git command; if the guard still cannot read its input, run ccwuji guard install \
                 --actor <name>",
            )
        })
}

/// The branches guard.json protects. Missing while its hooks run ("no-guard-config"), or not a guard config
/// ("bad-config"): exit 2 with the installer as owner and next `ccwuji guard install --actor <name>` (after mending or
/// removing guard.json by hand when it is not a guard config). Any other failure to read it: failure_report.
fn read_refs(git: &Git, common: &Path) -> Result<LandRefs, Report> {
    match read_guard_config(git) {
        Ok(Some(refs)) => Ok(refs),
        Ok(None) => Err(misconfigured(
            "no-guard-config",
            format!(
                "the guard's hooks ran but its config guard.json is missing from {}, so no move can be checked and \
                 the guard fails closed",
                common.join("wuji").display()
            ),
            "ccwuji guard install --actor <name>",
        )),
        Err(error @ GuardError::BadConfig { .. }) => Err(misconfigured(
            "bad-config",
            error.to_string(),
            "mend or remove guard.json by hand, then ccwuji guard install --actor <name>",
        )),
        Err(error) => Err(failure_report(VERB, &error.to_string())),
    }
}

/// A refusal the cli gives before guard_decide runs, rendered as guard_hook_report renders the guard's own.
fn refuse(why: String, next: &str) -> Report {
    guard_hook_report(&GuardVerdict::Refuse { why, owner: INSTALLER.to_string(), next: next.to_string() })
}

/// guard.json missing or not a guard config: a refusal's lines, owner and next, but exit Usage (configuration) under
/// its own outcome.
fn misconfigured(outcome: &str, why: String, next: &str) -> Report {
    Report { exit: ExitCode::Usage, outcome: outcome.into(), ..refuse(why, next) }
}
