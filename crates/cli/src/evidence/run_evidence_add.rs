//! run_evidence_add: `ccwuji evidence add <name> <commit or change ID> [--detail <text>] [--file <path>]`, one
//! evidence record written once under the land lock (land record_evidence; SPEC-cli 06, SPEC-land 10). --key names
//! the lock holder only, never passed to the op log: record_evidence draws its own op key, and a repeat is safe since
//! the same record again answers AlreadyRecorded.
//! No sibling test: it takes a real lock and runs git, the op log and land; parse_evidence_args_tests,
//! evidence_add_report_tests, evidence_error_report_tests and unknown_target_report_tests cover its decisions.
//! crates/cli/tests/land_runs/land_flow/evidence_add.rs covers it through the binary: recorded, already-recorded and
//! differs (exit 3, nothing moved); a bad name and a detail with a line break, exit 3 with nothing written; a change
//! ID resolved to its squash commit; --file attached, and an unreadable --file exit 2.
//! Integration tests to write (crates/cli/tests): the land lock held by a live pid, exit 4.

use std::path::Path;

use gitio::{Git, Oid};
use land::{EvidenceEntry, EvidenceRecord, RecordEvidenceAnswer};
use oplog::{KillPidProbe, LockName};

use super::{evidence_add_report, evidence_error_report, read_evidence_file, resolve_evidence_target, EvidenceAddWords};
use crate::args::{usage_report, UsageError};
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "evidence";

/// `--file` read whole first (read_evidence_file; an Err is evidence's usage report, exit 2, before any lock). Then,
/// under the land lock after recover (locked_act), keyed by --key or op_key("evidence", the common dir): the commit
/// resolved (resolve_evidence_target), land's record_evidence as the context's actor with the detail ("" when not
/// given) and the file (refused or failed: evidence_error_report). Recorded and AlreadyRecorded read the record back
/// with land's evidence_for for the JSON `record` (null when it cannot be read); evidence_add_report reports it.
pub fn run_evidence_add(context: &ShellContext, cwd: &Path, words: &EvidenceAddWords) -> Report {
    let args = &context.args;
    let file = match words.file.as_deref().map(|path| read_evidence_file(cwd, path)).transpose() {
        Ok(file) => file,
        Err(reason) => return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: args.json }),
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
        let commit = resolve_evidence_target(&git, &words.target)?;
        let detail = words.detail.as_deref().unwrap_or_default();
        let answer = land::record_evidence(&git, &words.name, &commit, &context.actor, detail, file.as_ref())
            .map_err(|error| evidence_error_report(&error))?;
        let read_back = match answer {
            RecordEvidenceAnswer::Differs { .. } => None,
            _ => read_back(&git, &commit, &words.name),
        };
        Ok(evidence_add_report(&answer, read_back.as_ref()))
    })
    .unwrap_or_else(|report| report)
}

/// The readable record named `name` among `commit`'s evidence; None when it cannot be read.
fn read_back(git: &Git, commit: &Oid, name: &str) -> Option<EvidenceRecord> {
    land::evidence_for(git, commit).ok()?.into_iter().find_map(|entry| match entry {
        EvidenceEntry::Record(record) if record.name == name => Some(record),
        _ => None,
    })
}
