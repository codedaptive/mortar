use crate::Git;
use std::path::PathBuf;

/// A Git whose repository does not exist: any git run in it would fail, so Ok(0) shows that none was made.
fn no_git() -> Git {
    Git {
        program: PathBuf::from("/nonexistent/disk-usage/git"),
        repo: PathBuf::from("/nonexistent/disk-usage/repo"),
        env: Vec::new(),
    }
}

#[test]
fn empty_list_is_zero_without_running_git() {
    assert_eq!(no_git().disk_usage_only::<&str>(&[]), Ok(0));
}
