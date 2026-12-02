//! decide_hooks_path: whether core.hooksPath names one hooks folder every worktree shares, on this host.

use super::decide_hooks_path_for::decide_hooks_path_for;
use super::HooksPathError;

/// Applies decide_hooks_path_for's rule for the host this was built for (its Windows rule on Windows) to
/// core.hooksPath as written in the config (None: the key is unset). decide_hooks_path_for lists the forms that pass.
pub(crate) fn decide_hooks_path(value: Option<&str>) -> Result<(), HooksPathError> {
    decide_hooks_path_for(value, cfg!(windows))
}
