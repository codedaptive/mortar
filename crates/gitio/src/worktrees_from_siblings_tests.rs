use crate::worktrees_from_siblings::worktrees_from_siblings;
use crate::{Oid, Worktree};
use ccvcslib::{Revision, SiblingWorkingCopy};
use std::path::{Path, PathBuf};

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

fn sibling(root: &str, revision: Option<&str>, branch: Option<&str>) -> SiblingWorkingCopy {
    SiblingWorkingCopy {
        root: PathBuf::from(root),
        revision: revision.map(|id| Revision(id.into())),
        branch: branch.map(String::from),
    }
}

/// The expected Worktree; `flags` is [bare, detached, locked, prunable], and every entry but a bare one has HEAD.
fn worktree(path: &str, branch: Option<&str>, flags: [bool; 4]) -> Worktree {
    let [bare, detached, locked, prunable] = flags;
    Worktree {
        path: PathBuf::from(path),
        head: (!bare).then(|| Oid::parse(HEAD).unwrap()),
        branch: branch.map(String::from),
        bare,
        detached,
        locked,
        prunable,
    }
}

#[test]
fn derives_each_worktree_from_its_sibling() {
    let on_disk = |root: &Path| root != Path::new("/w/gone");
    // The resolver stands in for canonicalizing: "/w/link" is "/w/held" spelled another way.
    let resolve = |root: &Path| if root == Path::new("/w/link") { PathBuf::from("/w/held") } else { root.to_path_buf() };
    let locked = [PathBuf::from("/w/held")];
    let main = Some("refs/heads/main");
    let topic = Some("refs/heads/t");
    let cases = [
        ("main on a branch", sibling("/r", Some(HEAD), main), worktree("/r", main, [false, false, false, false])),
        ("bare store", sibling("/srv/r.git", None, None), worktree("/srv/r.git", None, [true, true, false, false])),
        ("detached", sibling("/w/d", Some(HEAD), None), worktree("/w/d", None, [false, true, false, false])),
        ("locked", sibling("/w/held", Some(HEAD), None), worktree("/w/held", None, [false, true, true, false])),
        ("locked, spelled", sibling("/w/link", Some(HEAD), None), worktree("/w/link", None, [false, true, true, false])),
        ("root gone", sibling("/w/gone", Some(HEAD), topic), worktree("/w/gone", topic, [false, false, false, true])),
    ];
    for (name, input, expected) in cases {
        assert_eq!(worktrees_from_siblings(vec![input], on_disk, resolve, &locked), Ok(vec![expected]), "{name}");
    }
}

#[test]
fn keeps_order_and_refuses_a_revision_that_is_not_a_full_id() {
    let all = vec![sibling("/b", Some(HEAD), None), sibling("/a", Some(HEAD), Some("refs/heads/a"))];
    let paths: Vec<PathBuf> =
        worktrees_from_siblings(all, |_| true, Path::to_path_buf, &[]).unwrap().into_iter().map(|worktree| worktree.path).collect();
    assert_eq!(paths, [PathBuf::from("/b"), PathBuf::from("/a")]);
    assert!(worktrees_from_siblings(vec![sibling("/r", Some("abc"), None)], |_| true, Path::to_path_buf, &[]).is_err());
}
