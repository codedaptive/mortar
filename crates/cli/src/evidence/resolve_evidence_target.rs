//! resolve_evidence_target: the commit an evidence line names.
//! No sibling test: it runs git and land's read_squash; parse_evidence_args_tests covers how a word is told a change
//! ID, unknown_target_report_tests the refusal, and landing's pick_squash_ref_tests and squash_pick_report_tests the
//! change ID's resolution.
//! crates/cli/tests/land_runs/land_flow/evidence_add.rs and evidence_list.rs cover a change ID (its squash's commit),
//! a commit id, and a word naming no commit (exit 3, nothing written).
//! Integration tests to write (crates/cli/tests): a branch name; a change ID no squash ref carries (exit 3).

use gitio::{Git, Oid};

use super::{unknown_target_report, EvidenceTarget};
use crate::landing::{resolve_squash, SquashName};
use crate::report::{failure_report, Report};

const VERB: &str = "evidence";

/// Change: the commit of the squash whose ref under `refs/wuji/squash/` carries it, as would-merge resolves one
/// (resolve_squash; its refusals are the answer). Rev: the commit git resolves the word to (Git::rev_parse); a word
/// naming no commit is unknown_target_report, and a git failure failure_report (exit 5).
pub fn resolve_evidence_target(git: &Git, target: &EvidenceTarget) -> Result<Oid, Report> {
    match target {
        EvidenceTarget::Change(change) => {
            resolve_squash(git, VERB, &SquashName::Change(change.clone())).map(|squash| squash.commit)
        }
        EvidenceTarget::Rev(word) => match git.rev_parse(word) {
            Ok(Some(commit)) => Ok(commit),
            Ok(None) => Err(unknown_target_report(word)),
            Err(error) => Err(failure_report(VERB, &format!("git could not resolve {word:?}: {error}"))),
        },
    }
}
