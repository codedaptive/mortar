use crate::fixture::{commit, repo, set_ref, tree};
use gitio::{Git, RunOpts};
use std::fs;

#[test]
fn common_dir_from_a_linked_worktree_and_the_main_one_is_the_canonical_shared_store() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[("keep/deep/file", b"included\n")]), &[], "base\n");
    let linked = r.path.join("linked folder");
    r.git.worktree_add(&linked, &base, None).unwrap();
    r.git.worktree_fill(&linked).unwrap();
    let nested = Git { repo: linked.join("keep/deep"), ..r.git.clone() };
    assert_eq!(nested.common_dir().unwrap(), r.path.join(".git").canonicalize().unwrap());
    assert_eq!(r.git.common_dir().unwrap(), r.path.join(".git").canonicalize().unwrap());
}

/// The relative-gitdir case runs only on git 2.48 or newer, the first with worktree.useRelativePaths; the floor is
/// 2.46, so on an older git the rest of the test runs without it.
#[test]
fn worktree_list_reads_git_lock_markers_and_folders_gone_from_disk() {
    let lock = |git: &Git, folder: &std::path::Path| {
        git.run(&["worktree", "lock", folder.to_str().unwrap()], &RunOpts::default()).unwrap();
    };
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[("file", b"x\n")]), &[], "base\n");
    set_ref(&r.git, "refs/heads/main", &base);
    let (topic, held, vanished) = (r.path.join("topic"), r.path.join("held"), r.path.join("vanished"));
    r.git.worktree_add(&topic, &base, Some("topic")).unwrap();
    r.git.worktree_add(&held, &base, None).unwrap();
    r.git.worktree_add(&vanished, &base, None).unwrap();
    lock(&r.git, &held);
    // A worktree recorded with a relative gitdir (`../../../relative/.git` from its admin folder) and locked.
    let relative = has_relative_paths(&r.git).then(|| {
        let relative = r.path.join("relative");
        r.git.run(&["config", "worktree.useRelativePaths", "true"], &RunOpts::default()).unwrap();
        r.git.worktree_add(&relative, &base, None).unwrap();
        let gitdir = fs::read_to_string(r.path.join(".git/worktrees/relative/gitdir")).unwrap();
        assert!(gitdir.starts_with(".."), "the fixture must record a relative gitdir: {gitdir:?}");
        lock(&r.git, &relative);
        relative
    });
    let vanished_path = vanished.canonicalize().unwrap();
    fs::remove_dir_all(&vanished).unwrap();

    let list = r.git.worktree_list().unwrap();
    let flags = |path: &std::path::Path| {
        let entry = list.iter().find(|entry| entry.path == path).unwrap();
        (entry.branch.as_deref(), entry.detached, entry.locked, entry.prunable)
    };
    assert_eq!(list.len(), 4 + usize::from(relative.is_some()));
    assert_eq!(list[0].path, r.path.canonicalize().unwrap());
    assert_eq!(flags(&list[0].path), (Some("refs/heads/main"), false, false, false));
    assert_eq!(flags(&topic.canonicalize().unwrap()), (Some("refs/heads/topic"), false, false, false));
    assert_eq!(flags(&held.canonicalize().unwrap()), (None, true, true, false));
    assert_eq!(flags(&vanished_path), (None, true, false, true));
    if let Some(relative) = relative {
        assert_eq!(flags(&relative.canonicalize().unwrap()), (None, true, true, false));
    }
}

/// Whether the installed git is 2.48 or newer, read from the major and minor numbers of Git::system_version's `found`.
fn has_relative_paths(git: &Git) -> bool {
    let found = git.system_version().unwrap().found;
    let mut numbers = found.split(|c: char| !c.is_ascii_digit()).map(|part| part.parse::<u32>().unwrap());
    (numbers.next().unwrap(), numbers.next().unwrap()) >= (2, 48)
}
