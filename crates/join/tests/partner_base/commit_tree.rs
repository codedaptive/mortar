//! `Fixture::commit_tree`: writes a commit by the fixture author with the given committer.
use super::author_date::AUTHOR_DATE;
use super::author_email::AUTHOR_EMAIL;
use super::author_name::AUTHOR_NAME;
use super::support::Fixture;
use gitio::Oid;
use std::ffi::OsString;
use testkit::{raw_git, RawGitOpts};

impl Fixture {
    /// `commit-tree` of `tree` on `parents` with `message` on stdin, by the fixture author and the `committer` variables.
    pub fn commit_tree(&self, tree: &Oid, parents: &[Oid], message: &str, committer: &[(&str, &str)]) -> Oid {
        let mut args = vec!["commit-tree", tree.as_str()];
        for parent in parents { args.extend(["-p", parent.as_str()]); }
        let author = [("GIT_AUTHOR_NAME", AUTHOR_NAME), ("GIT_AUTHOR_EMAIL", AUTHOR_EMAIL), ("GIT_AUTHOR_DATE", AUTHOR_DATE)];
        let env = author.iter().chain(committer).map(|(name, value)| (OsString::from(name), OsString::from(value))).collect();
        let out = raw_git(&self.repo.path, &args, &RawGitOpts { stdin: Some(message.as_bytes().to_vec()), env, cwd: None });
        Oid::parse(std::str::from_utf8(&out.stdout).unwrap().trim_end()).unwrap()
    }
}
