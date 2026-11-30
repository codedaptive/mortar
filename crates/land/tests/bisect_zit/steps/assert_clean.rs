use crate::history::{run, History};

/// The repository's own worktree is the only one, and no git bisect state was written.
pub fn assert_clean(history: &History) {
    let path = &history.repo.path;
    let list = run(path, &["worktree", "list", "--porcelain"]);
    assert_eq!(list.lines().filter(|line| line.starts_with("worktree ")).count(), 1, "{list}");
    assert_eq!(run(path, &["for-each-ref", "refs/bisect"]), "");
    let bisect_files = std::fs::read_dir(path.join(".git"))
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().file_name().to_string_lossy().starts_with("BISECT_"))
        .count();
    assert_eq!(bisect_files, 0);
}
