//! hooked_refusal_text: the sentence naming a commit hook that refused a Git::commit_with_hooks commit, shared by
//! SaveError's and CommitPathsFailure's Display. hooked_refusal_text_tests.rs checks its text.

use gitio::HookedCommitRefusal;

/// Names the hook and its exit code as git gave it (128 plus the signal for a hook killed by one). The hook's
/// output is left out: the caller shows it as the hook wrote it.
pub(crate) fn hooked_refusal_text(refusal: &HookedCommitRefusal) -> String {
    format!("the {} hook refused the commit with exit code {}", refusal.hook, refusal.code)
}
