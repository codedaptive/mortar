//! Throwaway repositories and objects built with raw git, never with a method under test.
use crate::support::{raw_opts, GitRepo};
use gitio::{Git, Oid};
use testkit::{raw_git, RawGitOpts};

/// A fresh repository; fixture commits take the identity testkit writes into its config,
/// unless GIT_AUTHOR_*/GIT_COMMITTER_* in the environment override it.
pub fn repo() -> GitRepo {
    GitRepo::new()
}

/// The id of `bytes` written as a blob.
pub fn blob(git: &Git, bytes: &[u8]) -> Oid {
    oid(git, &["hash-object", "-w", "--stdin"], &RawGitOpts { stdin: Some(bytes.to_vec()), ..raw_opts() })
}

/// A tree of `(mode, path, object)` entries, built in a fixture-only index.
pub fn tree(git: &Git, entries: &[(&str, &str, &Oid)]) -> Oid {
    let index = git.repo.join(".git/typed-refusals-fixture-index");
    let mut opts = raw_opts();
    opts.env.push(("GIT_INDEX_FILE".into(), index.into_os_string()));
    raw_git(&git.repo, &["read-tree", "--empty"], &opts);
    for (mode, path, object) in entries {
        raw_git(&git.repo, &["update-index", "--add", "--cacheinfo", mode, object.as_str(), path], &opts);
    }
    oid(git, &["write-tree"], &opts)
}

/// A tree of plain files.
pub fn files(git: &Git, files: &[(&str, &[u8])]) -> Oid {
    let blobs: Vec<(&str, Oid)> = files.iter().map(|(path, bytes)| (*path, blob(git, bytes))).collect();
    let entries: Vec<(&str, &str, &Oid)> = blobs.iter().map(|(path, id)| ("100644", *path, id)).collect();
    tree(git, &entries)
}

fn oid(git: &Git, args: &[&str], opts: &RawGitOpts) -> Oid {
    Oid::parse(String::from_utf8(raw_git(&git.repo, args, opts).stdout).unwrap().trim_end()).unwrap()
}
