//! run_land: `ccwuji land <commit>`, a reviewed squash landed on integration under the land lock as a member of the
//! landing batch (land land_batch_checked, under the config's evidence rule), and the integration folder moved with
//! integration. --key names the lock holder only, never passed to the op log; repeat safety comes from land's
//! answers (a repeat of a landed squash answers Landed) and from the stopped-move finish: before land's call,
//! finish_stopped_move moves an integration folder a stopped run left on the old commit onto integration's tip.
//! The folder's HEAD is never the measure of where it stands: it is the branch's tip once land moves the ref. A
//! refused move after the landing is not finished by a repeat, since another zone may append to the batch meanwhile.
//! No sibling test: it takes a real lock and runs git, the op log and land; parse_land_args_tests,
//! land_report_tests, note_finished_move_tests and landing's land_error_report_tests, evidence_refusal_report_tests
//! and with_no_evidence_required_tests cover its decisions.
//! The integration tests in crates/cli/tests/land_runs/land_flow/ cover it through the binary: landing.rs land by
//! fast-forward and by merge commit, with and without an integration folder, conflicted (exit 1 with the files and
//! integration unmoved), another zone's squash landing in the batch, a repeat after Landed answering landed with no
//! further op, a change ID word (exit 2), the land lock held by a live pid (exit 4) and without a config (exit 2,
//! next ccwuji init); batch.rs two zones landing as one batch in order, a repeat of the first member reporting the
//! batch's tip, a second squash of a zone already in the batch refused (zone-in-batch), and a batch of one keeping
//! the single-landing text; killed.rs the stopped-move finish (a kill after land's op and before the folder move,
//! then a plain repeat moves the folder and the report's first line says so); stopped.rs a staged edit in the
//! integration folder left untouched while the peer's squash lands, a repeat refusing a staged edit to a moved path
//! or an unmerged folder index, and a refused move after the landing cleared, backed out and landed again.
//! crates/cli/tests/land_runs/land_flow/evidence_land.rs covers the evidence answers: evidence-missing with integration
//! unmoved, landed once `approval` is recorded, and no-evidence-rule; land_flow/no_evidence_required.rs the "no
//! evidence required" line.
//! Integration tests to write (not written here): the acceptance checks of land.

use std::path::Path;

use ::land::{BatchLandAnswer, EvidenceChecked, EvidenceRule, LandRefs};
use gitio::{Git, Oid};
use oplog::{read_op_log, KillPidProbe, LockName};

use super::{land_report, parse_land_args};
use crate::args::{usage_report, UsageError};
use crate::guard::guard_refs_for;
use crate::integration_folder::{
    finish_stopped_move, integration_tip, last_integration_old, move_integration_folder, note_finished_move,
    stopped_before_move, RefusedMoveNext,
};
use crate::config::Config;
use crate::landing::{
    evidence_refusal_report, land_error_report, read_batch, resolve_squash, with_no_evidence_required,
    EvidenceRefusal, SquashName,
};
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "land";

/// Every answer once the config is loaded ends with the "no evidence required" line when its rule has both lists
/// empty (with_no_evidence_required). The commit read by parse_land_args (an Err is land's usage report, exit 2,
/// before git runs); then, under the land lock after recover (locked_act), keyed by --key or op_key("land", the
/// common dir), a stopped integration folder move finished (finish_stopped_move) and land() run. A finished stopped
/// move is the first line of every report after it, refusals included (note_finished_move).
pub fn run_land(context: &ShellContext, cwd: &Path) -> Report {
    let Some(config) = &context.config else {
        return failure_report(VERB, "no config for a verb that needs it; the shell loads it before land runs");
    };
    with_no_evidence_required(locked_land(context, config, cwd), config.evidence.as_ref())
}

fn locked_land(context: &ShellContext, config: &Config, cwd: &Path) -> Report {
    let args = &context.args;
    let commit = match parse_land_args(&args.rest) {
        Ok(commit) => commit,
        Err(reason) => return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json }),
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let refs = guard_refs_for(config);
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    let repeat = format!("ccwuji land {commit} --actor <name>");
    locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
        let finished = finish_stopped_move(&git, &common, VERB, &refs.integration_branch, &context.actor, &repeat)?;
        land(&git, &common, &refs, commit, &context.actor, &repeat, config.evidence.as_ref())
            .map(|report| note_finished_move(report, finished.as_ref()))
            .map_err(|report| note_finished_move(report, finished.as_ref()))
    })
    .unwrap_or_else(|report| report)
}

/// The squash at `commit` read (resolve_squash), integration's tip read (`before`), and land's land_batch_checked
/// under `rule` (an error: land_error_report; NoRule or EvidenceMissing: evidence_refusal_report, nothing moved).
/// Conflicted, Busy and ZoneInBatch move no folder; Conflicted also reads the landing batch. On Landed integration's
/// tip is read again (`after`) and reported as its tip (a repeat of an earlier member answers that member's commit),
/// then the op log and the batch are read: each of those reads' errors is exit 3 "folder-not-moved" led by the landed
/// line (stopped_before_move; without the tip when the tip read failed), `repeat` as next. The folder moves to `after`
/// from the old value of the last op that moved integration (last_integration_old), or `before` when there is none or
/// it is `after`; a repeat re-runs that move. A refused move's next clears what blocks the folder, backs out the
/// batch and lands again each squash that stands (RefusedMoveNext::BackOutThenLandAgain).
fn land(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    commit: Oid,
    actor: &str,
    repeat: &str,
    rule: Option<&EvidenceRule>,
) -> Result<Report, Report> {
    let squash = resolve_squash(git, VERB, &SquashName::Commit(commit))?;
    let integration = &refs.integration_branch;
    let before = integration_tip(git, VERB, integration)?;
    let answer = match ::land::land_batch_checked(git, refs, &squash, actor, rule)
        .map_err(|error| land_error_report(VERB, &error, integration))?
    {
        EvidenceChecked::Done(answer) => answer,
        EvidenceChecked::NoRule => return Ok(evidence_refusal_report(&EvidenceRefusal::NoRule, None, refs)),
        EvidenceChecked::EvidenceMissing { commit, names } => {
            return Ok(evidence_refusal_report(&EvidenceRefusal::EvidenceMissing { commit, names }, None, refs))
        }
    };
    match &answer {
        BatchLandAnswer::Landed { .. } => {}
        BatchLandAnswer::Conflicted { .. } => return Ok(land_report(&squash, &answer, &read_batch(git, VERB)?, None)),
        BatchLandAnswer::Busy { .. } | BatchLandAnswer::ZoneInBatch { .. } => {
            return Ok(land_report(&squash, &answer, &[], None))
        }
    }
    let after = integration_tip(git, VERB, integration).map_err(|error| {
        stopped_before_move(&format!("landed change {} (commit {})", squash.change_id, squash.commit), error, repeat)
    })?;
    let done = format!("landed change {}: integration is at {after}", squash.change_id);
    let log = read_op_log(common).map_err(|_| {
        stopped_before_move(&done, failure_report(VERB, "the op log could not be read"), repeat)
    })?;
    // An old equal to `after` is replaced by `before`: move_integration_folder answers Ok(None) ("no integration
    // folder to move") when old == new, which would be false when a folder exists; old == after happens only when
    // the log's last integration op is a move of integration back to that op's old value that the op log does not
    // hold (last_integration_old skips moves that leave the ref where it was).
    let old = last_integration_old(&log.records, &format!("refs/heads/{integration}"))
        .filter(|old| *old != after)
        .unwrap_or(before);
    let batch = read_batch(git, VERB).map_err(|error| stopped_before_move(&done, error, repeat))?;
    let folder = move_integration_folder(
        git,
        VERB,
        integration,
        &old,
        &after,
        actor,
        &done,
        repeat,
        RefusedMoveNext::BackOutThenLandAgain,
    )?;
    Ok(land_report(&squash, &BatchLandAnswer::Landed { integration: after }, &batch, folder.as_deref()))
}
