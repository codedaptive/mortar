//! run_evidence_list: `ccwuji evidence list <commit or change ID>`, a commit's evidence and what the config's rule
//! still needs for it (land evidence_for; SPEC-cli 06, SPEC-land 10). Read only: no lock, no op.
//! No sibling test: it runs git and land; evidence_list_report_tests and unknown_target_report_tests cover its
//! decisions.
//! crates/cli/tests/land_runs/land_flow/evidence_list.rs covers it through the binary: the missing names by stage before
//! and after a record, by commit and by change ID; no rule (the no-rule line, JSON missing null); both lists empty
//! (the no-evidence-required line, missing []).
//! Integration tests to write (crates/cli/tests): a garbage record listed as unreadable and missing; the op log and
//! the land lock untouched.

use std::path::Path;

use gitio::Git;

use super::{evidence_list_report, resolve_evidence_target, EvidenceTarget};
use crate::config::Config;
use crate::report::{failure_report, Report};

const VERB: &str = "evidence";

/// The commit resolved (resolve_evidence_target; its refusal is the answer), land's evidence_for of it (a git
/// failure is failure_report, exit 5), then evidence_list_report with the config's rule. What the rule still needs is
/// land's missing_names over those same entries, for the `land` then the `publish` names: what missing_evidence
/// answers for that commit at each stage, read once.
pub fn run_evidence_list(config: &Config, cwd: &Path, target: &EvidenceTarget) -> Report {
    let git = Git::new(cwd);
    let commit = match resolve_evidence_target(&git, target) {
        Ok(commit) => commit,
        Err(report) => return report,
    };
    match land::evidence_for(&git, &commit) {
        Ok(entries) => evidence_list_report(&commit, &entries, config.evidence.as_ref()),
        Err(error) => failure_report(VERB, &format!("git could not read the evidence of {commit}: {error}")),
    }
}
