//! hooks_path_configured_from_vcs: ccvcslib's answer to question 47 (`hooks_folder`) as Git::hooks_path_configured's.

use crate::GitError;
use ccvcslib::{HooksFolder, VcsError};

/// What git says, under ccvcslib's LC_ALL=C, when `rev-parse --git-path hooks` meets an empty core.hooksPath.
const EMPTY_HOOKS_PATH: &str = "fatal: The empty string is not a valid path";

/// The folder's `configured` value. Question 47 resolves the folder before it reads core.hooksPath, and git refuses an
/// empty core.hooksPath there (exit 128, EMPTY_HOOKS_PATH), so a failure with that exit
/// code and message is read as the empty value, Some(""). Every other error is as GitError::from reads it.
pub(crate) fn hooks_path_configured_from_vcs(
    answer: Result<HooksFolder, VcsError>,
) -> Result<Option<String>, GitError> {
    match answer {
        Ok(folder) => Ok(folder.configured),
        Err(VcsError::Failed(failure))
            if failure.exit_status == Some(128) && failure.message.trim() == EMPTY_HOOKS_PATH =>
        {
            Ok(Some(String::new()))
        }
        Err(error) => Err(GitError::from(error)),
    }
}
