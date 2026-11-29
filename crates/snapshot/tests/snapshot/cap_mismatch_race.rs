//! A working-copy change between the full and capped tree builds must not move the snapshot.
use crate::support::{assert_snapshot_written, child_repo, fixture_target, run, shim_child, tree_names, write, write_child_outcome, Fixture};
use gitio::Git;
use oplog::oplog_path;
use snapshot::{saved_state, snapshot, RefusedFile};
use std::{fs, path::PathBuf};

#[test]
fn added_file_between_tree_builds_is_named_without_changing_snapshot() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "large.bin", b"12345678");
    let first = snapshot(&f.git, &f.repo.path, &f.target, &[], 3).unwrap();
    assert_snapshot_written(&f, &first, &f.head);
    assert_eq!(first.refused, vec![RefusedFile { path: PathBuf::from("large.bin"), size: 8, cap: 3 }]);
    assert_eq!(tree_names(&f.git, &first.tree), ["root.txt"]);
    let before_log = fs::read(oplog_path(&f.common)).unwrap();
    let before_index = fs::read(f.common.join("index")).unwrap();
    let before_commits = commit_ids(&f);

    for call in ["snapshot", "saved_state"] {
        // The first write-tree completes the full tree, before the capped tree starts.
        let outcome = shim_child(&f, b"if has_arg write-tree \"$@\" && mkdir \"$(dirname \"$0\")/added-once\" 2>/dev/null; then\n  status=0\n  \"$real_git\" \"$@\" || status=$?\n  if [ \"$status\" -eq 0 ]; then printf x >\"$MORTAR_CHILD_REPO/late.txt\"; fi\n  exit \"$status\"\nfi\nexec \"$real_git\" \"$@\"\n", "cap_mismatch_race::child", &[("MORTAR_CAP_CALL", call.into())]);
        assert_eq!(outcome, "Err(CapMismatch { paths: [\"late.txt\"] })", "{call}");
        assert_eq!(fs::read(oplog_path(&f.common)).unwrap(), before_log, "{call}");
        assert_eq!(fs::read(f.common.join("index")).unwrap(), before_index, "{call}");
        assert_eq!(commit_ids(&f), before_commits, "{call}");
        assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()), "{call}");
        assert_eq!(f.git.read_ref(&f.refname).unwrap(), Some(first.commit.clone()), "{call}");
        assert_eq!(fs::read(f.repo.path.join("large.bin")).unwrap(), b"12345678", "{call}");
        assert_eq!(fs::read(f.repo.path.join("root.txt")).unwrap(), b"base\n", "{call}");
        assert_eq!(fs::read(f.repo.path.join("late.txt")).unwrap(), b"x", "{call}");
        fs::remove_file(f.repo.path.join("late.txt")).unwrap();
    }
}

#[test]
#[ignore = "invoked by shim_child with a per-process git shim"]
fn child() {
    let repo = child_repo();
    let git = Git::new(&repo);
    let target = fixture_target();
    let outcome = match std::env::var("MORTAR_CAP_CALL").unwrap().as_str() {
        "snapshot" => snapshot(&git, &repo, &target, &[], 3).map(|_| ()),
        "saved_state" => saved_state(&git, &repo, &target, &[], 3).map(|_| ()),
        other => panic!("unknown call {other}"),
    };
    write_child_outcome(&format!("{outcome:?}"));
}

fn commit_ids(f: &Fixture) -> Vec<String> {
    let raw = run(&f.git, &["cat-file", "--batch-all-objects", "--batch-check=%(objecttype) %(objectname)"]);
    let mut commits: Vec<_> = std::str::from_utf8(&raw).unwrap().lines()
        .filter_map(|line| line.strip_prefix("commit ").map(str::to_owned)).collect();
    commits.sort();
    commits
}
