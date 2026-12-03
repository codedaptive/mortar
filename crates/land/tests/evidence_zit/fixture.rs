//! The evidence ZITs' throwaway repository: a base commit and a second commit on it, made with plain git and a fixed
//! identity and date, never with land's own code. Storage is read back with plain git (rev-parse, cat-file, ls-tree)
//! and the op log with oplog's reader; a record land did not write is made by hand with plain git.

use crate::plain_git::{commit, plain, set_identity, tree};
use gitio::{Git, Oid};
use oplog::{read_op_log, OpRecord};
use std::path::PathBuf;
use testkit::TestRepo;

/// The actor every case records as.
pub const ACTOR: &str = "zit@host";

pub struct Fixture {
    pub repo: TestRepo,
    pub git: Git,
    pub common: PathBuf,
    /// The commit evidence is recorded for.
    pub base: Oid,
    /// A second commit, on the base, with another tree.
    pub other: Oid,
}

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        set_identity(&repo.path);
        let base = commit(&git, &tree(&git, &[("a.txt", "base\n")]), &[], "base\n");
        let other = commit(&git, &tree(&git, &[("a.txt", "other\n")]), std::slice::from_ref(&base), "other\n");
        Fixture { common: repo.path.join(".git"), repo, git, base, other }
    }

    /// Plain git's stdout for `args`, as text.
    pub fn out(&self, args: &[&str]) -> String {
        String::from_utf8(plain(&self.repo.path, args, &[])).unwrap()
    }

    /// The id plain git's rev-parse gives `rev`, which must name an object.
    pub fn rev(&self, rev: &str) -> String {
        self.out(&["rev-parse", "--verify", rev]).trim_end().to_string()
    }

    /// The op log's evidence-record records, in log order.
    pub fn evidence_ops(&self) -> Vec<OpRecord> {
        read_op_log(&self.common).unwrap().records.into_iter().filter(|r| r.kind == "evidence-record").collect()
    }

    /// A record made by hand with plain git: a parentless commit whose tree holds `evidence.json` with `text`, set at
    /// `refname` with plain git's update-ref.
    pub fn hand_record(&self, refname: &str, text: &str) -> Oid {
        let record = commit(&self.git, &tree(&self.git, &[("evidence.json", text)]), &[], "evidence by hand\n");
        self.out(&["update-ref", refname, record.as_str()]);
        record
    }
}
