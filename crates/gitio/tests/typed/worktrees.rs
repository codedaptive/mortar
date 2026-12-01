use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use gitio::Git;
use std::fs;
use std::path::{Path, PathBuf};
use testkit::raw_git;

#[test]
fn common_dir_from_a_linked_worktree_and_the_main_one_is_the_canonical_shared_store() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[("keep/deep/file", b"included\n")]), &[], "base\n");
    let linked = r.path.join("linked folder");
    r.git.worktree_add(&linked, &base, None).unwrap();
    r.git.worktree_fill(&linked).unwrap();
    let nested = Git::new(linked.join("keep/deep"));
    assert_eq!(nested.common_dir().unwrap(), gitio::git_path(&r.path.join(".git").canonicalize().unwrap()));
    assert_eq!(r.git.common_dir().unwrap(), gitio::git_path(&r.path.join(".git").canonicalize().unwrap()));
}

/// The relative-gitdir case runs only on git 2.48 or newer, the first with worktree.useRelativePaths; the floor is
/// 2.46, so on an older git the rest of the test runs without it.
#[test]
fn worktree_list_reads_folders_gone_from_disk_and_relative_gitdirs() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[("file", b"x\n")]), &[], "base\n");
    set_ref(&r.git, "refs/heads/main", &base);
    let (topic, detached, vanished) = (r.path.join("topic"), r.path.join("detached"), r.path.join("vanished"));
    r.git.worktree_add(&topic, &base, Some("topic")).unwrap();
    r.git.worktree_add(&detached, &base, None).unwrap();
    r.git.worktree_add(&vanished, &base, None).unwrap();
    // A worktree recorded with a relative gitdir (`../../../relative/.git` from its admin folder).
    let relative = has_relative_paths(&r.git).then(|| {
        let relative = r.path.join("relative");
        raw_git(&r.git.repo, &["config", "worktree.useRelativePaths", "true"], &raw_opts());
        r.git.worktree_add(&relative, &base, None).unwrap();
        let gitdir = fs::read_to_string(r.path.join(".git/worktrees/relative/gitdir")).unwrap();
        assert!(gitdir.starts_with(".."), "the fixture must record a relative gitdir: {gitdir:?}");
        relative
    });
    let vanished_path = listed(&vanished);
    fs::remove_dir_all(&vanished).unwrap();

    let list = r.git.worktree_list().unwrap();
    let flags = |path: &Path| {
        let entry = list.iter().find(|entry| entry.path == path).unwrap();
        (entry.branch.as_deref(), entry.detached, entry.prunable)
    };
    assert_eq!(list.len(), 4 + usize::from(relative.is_some()));
    assert_eq!(list[0].path, listed(&r.path));
    assert_eq!(flags(&list[0].path), (Some("refs/heads/main"), false, false));
    assert_eq!(flags(&listed(&topic)), (Some("refs/heads/topic"), false, false));
    assert_eq!(flags(&listed(&detached)), (None, true, false));
    assert_eq!(flags(&vanished_path), (None, true, true));
    if let Some(relative) = relative {
        assert_eq!(flags(&listed(&relative)), (None, true, false));
    }
}

/// The path worktree_list reports for an existing folder: canonical, in the form git accepts.
fn listed(path: &Path) -> PathBuf {
    gitio::git_path(&path.canonicalize().unwrap())
}

/// Whether the installed git is 2.48 or newer, read from the major and minor numbers of Git::system_version's `found`.
fn has_relative_paths(git: &Git) -> bool {
    let found = git.system_version().unwrap().found;
    let mut numbers = found.split(|c: char| !c.is_ascii_digit()).map(|part| part.parse::<u32>().unwrap());
    (numbers.next().unwrap(), numbers.next().unwrap()) >= (2, 48)
}
