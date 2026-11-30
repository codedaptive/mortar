//! Builds a tree of the fixture's base contents with literal changes, by raw git.

use super::oid::oid;
use super::support::Fixture;
use gitio::Oid;
use testkit::{raw_git, RawGitOpts};

/// Raw git builds an independent literal-contents oracle, not Join's folder-tree composition routine.
pub(super) fn tree(f: &Fixture, changes: &[(&str, &[u8])]) -> Oid {
    let opts = RawGitOpts { env: vec![("GIT_INDEX_FILE".into(), f.repo.path.join(".git/restore-index").into_os_string())],
        ..RawGitOpts::default() };
    raw_git(&f.repo.path, &["read-tree", f.tree.as_str()], &opts);
    for (path, bytes) in changes {
        let blob = raw_git(&f.repo.path, &["hash-object", "-w", "--stdin"], &RawGitOpts { stdin: Some(bytes.to_vec()), ..opts.clone() });
        let blob = std::str::from_utf8(&blob.stdout).unwrap().trim_end();
        raw_git(&f.repo.path, &["update-index", "--add", "--cacheinfo", "100644", blob, path], &opts);
    }
    oid(&raw_git(&f.repo.path, &["write-tree"], &opts).stdout)
}
