//! HookedCommitRefusal: the commit hook that refused a Git::commit_with_hooks commit. A declaration only;
//! hooked_commit_outcome_from_vcs_tests exercises it.

/// The hook that refused and what it wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookedCommitRefusal {
    /// The hook's name: "pre-commit" or "commit-msg", as HookRefusal names it.
    pub hook: &'static str,
    /// The hook's exit code; 128 plus the signal for a hook killed by one.
    pub code: i32,
    /// The hook's stdout then its stderr as one text, as git gives them back, bytes that are not UTF-8 replaced.
    pub output: String,
}
