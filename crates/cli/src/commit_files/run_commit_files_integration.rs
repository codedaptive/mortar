//! run_commit_files_integration: `ccwuji commit-files` in the integration folder, named paths committed onto integration
//! inside the landing in flight by land's commit_files_with_commit_hooks, under the land lock.
//! The pre-commit and commit-msg hooks (from the common dir's hooks folder, or core.hooksPath when set) run before the
//! commit is written, as `git commit` runs them; the committed message is the one commit-msg leaves; a refusal is
//! exit 3 through hooked_commit_refusal_report with no commit written and integration unmoved; Same runs no hooks.
//! --key names the lock holder only, never passed to the op log: land's commit_files_with_commit_hooks draws its own
//! op key, and repeat safety comes from its answers (Same).
//! No sibling test: it takes a real lock and runs git, the hooks, the op log and land; commit_files_report_tests and
//! commit_files_error_report_tests cover its decisions. The integration tests
//! crates/cli/tests/land_runs/run_commit_files_tests.rs (a commit after a real landing, parented by the landed commit
//! and pushed by publish; without a landing, refused with integration unmoved) and
//! crates/cli/tests/land_runs/run_commit_files_hooks_tests.rs (a refusing pre-commit or commit-msg is exit 3 with
//! integration unmoved; a commit-msg rewrite is the committed message; Same runs no hook) cover it through the binary.

use std::path::{Path, PathBuf};

use gitio::Git;
use land::{CommitFilesAnswer, HookedCommitFilesCommitError};
use oplog::{KillPidProbe, LockName};

use super::{commit_files_error_report, commit_files_report};
use crate::config::Config;
use crate::guard::guard_refs_for;
use crate::lock::locked_act;
use crate::opkey::op_key;
use crate::report::{failure_report, hooked_commit_refusal_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "commit-files";
const NEXT: &str = "ccwuji publish --actor <name> pushes it with the batch; ccwuji back-out --actor <name> drops it with the batch";

/// `top` is the integration folder's top. Under the land lock after recover (locked_act), keyed by --key or
/// op_key("commit-files", the common dir): refs/heads/<integration>'s tip read (git failing or the branch missing is
/// failure_report), then land's commit_files_with_commit_hooks of `paths` with `message` as the context's actor,
/// which runs the pre-commit and commit-msg hooks. Committed and Same are commit_files_report from that tip; a hook
/// refusal is hooked_commit_refusal_report with the nothing-moved line; any other refusal is
/// commit_files_error_report.
pub(super) fn run_commit_files_integration(
    context: &ShellContext,
    config: &Config,
    top: &Path,
    paths: &[PathBuf],
    message: &str,
) -> Report {
    let git = Git::new(top);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let integration = &config.integration_branch;
    let integration_ref = format!("refs/heads/{integration}");
    let key = op_key(context.args.key.as_deref(), VERB, &common, &[]);
    locked_act(&git, &common, &LockName::Land, &key, &KillPidProbe, VERB, || {
        let old = match git.read_ref(&integration_ref) {
            Ok(Some(tip)) => tip,
            Ok(None) => return Err(failure_report(VERB, &format!("{integration_ref} does not exist"))),
            Err(_) => return Err(failure_report(VERB, &format!("git could not read {integration_ref}"))),
        };
        Ok(match land::commit_files_with_commit_hooks(&git, &guard_refs_for(config), paths, message, &context.actor) {
            Ok(CommitFilesAnswer::Committed { commit }) => {
                commit_files_report(&integration_ref, &old, Some(&commit), paths, NEXT.to_string())
            }
            Ok(CommitFilesAnswer::Same) => commit_files_report(&integration_ref, &old, None, paths, NEXT.to_string()),
            Err(HookedCommitFilesCommitError::CommitFiles(error)) => commit_files_error_report(&error, integration),
            Err(HookedCommitFilesCommitError::Refused(refusal)) => hooked_commit_refusal_report(
                VERB,
                &refusal,
                &format!("no commit was written; {integration_ref} did not move and the folder's index is as it was"),
            ),
        })
    })
    .unwrap_or_else(|report| report)
}
