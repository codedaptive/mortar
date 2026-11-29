//! Independent real Git object fixtures; only the fixture's disposable files/refs are changed.
use crate::support::{oid, raw, stdin, Fixture, REQUEST, ZONE};
use gitio::Oid;
use testkit::{raw_git, RawGitOpts};

pub fn tree(f: &Fixture, parent: &Oid, blobs: &[(&str, &[u8])], remove: &[&str], links: &[(&str, &Oid)]) -> Oid {
    let (repo, index) = (&f.git.repo, f.common.join("resolve-validation-oracle-index"));
    let with_index = RawGitOpts { env: vec![("GIT_INDEX_FILE".into(), index.into())], ..Default::default() };
    let indexed = |args: &[&str]| raw_git(repo, args, &with_index).stdout;
    indexed(&["read-tree", parent.as_str()]);
    for path in remove { indexed(&["update-index", "--force-remove", "--", path]); }
    for (path, bytes) in blobs {
        let id = oid(&raw_git(repo, &["hash-object", "-w", "--stdin"], &stdin(bytes)).stdout);
        indexed(&["update-index", "--add", "--cacheinfo", "100644", id.as_str(), path]);
    }
    for (path, id) in links { indexed(&["update-index", "--add", "--cacheinfo", "160000", id.as_str(), path]); }
    oid(&indexed(&["write-tree"]))
}

pub fn commit(f: &Fixture, parent: &Oid, tree: &Oid, message: &str) -> Oid {
    oid(&raw_git(&f.git.repo, &["commit-tree", tree.as_str(), "-p", parent.as_str()], &stdin(message.as_bytes())).stdout)
}

pub fn set_zone(f: &Fixture, tip: &Oid) { raw(&f.git, &["update-ref", ZONE, tip.as_str()]); }

/// Called only while constructing a fresh fixture, before any local work is added.
pub fn set_request(f: &Fixture, tip: &Oid) {
    raw(&f.git, &["update-ref", REQUEST, tip.as_str()]);
    raw(&f.local(), &["checkout", "--force", "req/core/task"]);
    assert_eq!(raw(&f.local(), &["write-tree"]), format!("{}\n", f.git.commit_info(tip).unwrap().tree).as_bytes());
}

pub fn rebase_records(f: &Fixture) -> Vec<oplog::OpRecord> {
    f.records().into_iter().filter(|r| r.kind == "join-rebase").collect()
}

pub fn assert_one_rebase(f: &Fixture, old: &Oid, new: &Oid) {
    let records = rebase_records(f);
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].phase, oplog::OpPhase::Intent);
    assert_eq!(records[1].phase, oplog::OpPhase::Done);
    assert_eq!(records[1].result, Some(oplog::OpResult::Moved));
    assert_eq!(records[0].op_id, records[1].op_id);
    for r in records {
        assert_eq!(r.actor, "core/task");
        assert_eq!(r.moves, vec![oplog::RefMove { refname: REQUEST.into(), old: Some(old.clone()), new: new.clone() }]);
    }
}
