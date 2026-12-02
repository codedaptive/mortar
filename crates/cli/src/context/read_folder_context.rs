//! Reads the Wuji folder holding a directory: its worktree, git dirs and record.
//! No unit test: it runs git and reads a real file; context_report_tests covers what each error answers.
//! With the ccwuji binary as a child process and the first agent verb (ccwuji join): run outside any git repository it is
//! a usage error, exit 2, outcome "not-a-repository" (the integration test
//! crates/cli/tests/log_restore_runs/run_git_floor_tests.rs,
//! ccwuji_join_with_git_2_46_outside_a_repository_is_usage_not_a_repository). Integration tests to write (not written
//! here), in a throwaway repository: run in a worktree with no Wuji record (the main checkout) it is refused,
//! exit 3, outcome "not-a-folder", naming the worktree's top; run in a subfolder of a request folder it finds that
//! folder (toplevel, its own git dir, the shared common dir) and its record; a record file holding text that is not
//! a record is refused, exit 3, naming the file.

use std::path::Path;

use folders::make::read_folder_record;
use gitio::Git;

use super::{repository_error, ContextError, FolderContext};

/// The folder whose worktree holds `cwd`. Git refusing toplevel with an exit code means `cwd` is in no
/// repository (NotARepository); with none, git itself failed (Git). A worktree without a record is NotAFolder.
pub fn read_folder_context(cwd: &Path) -> Result<FolderContext, ContextError> {
    let git = Git::new(cwd);
    let toplevel = git.toplevel().map_err(|error| repository_error(cwd, error))?;
    let git_dir = git.git_dir(&toplevel).map_err(ContextError::Git)?;
    let common = git.common_dir().map_err(ContextError::Git)?;
    match read_folder_record(&git_dir).map_err(ContextError::Record)? {
        Some(record) => Ok(FolderContext { toplevel, git_dir, common, record }),
        None => Err(ContextError::NotAFolder { toplevel }),
    }
}
