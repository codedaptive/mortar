use std::fs;
use std::path::PathBuf;

use gitio::{Git, Oid};
use testkit::{raw_git, RawGitOpts, TestRepo};

use super::{commit, set_ref};

pub struct RenameLayout {
    pub repo: TestRepo,
    pub git: Git,
    pub common: PathBuf,
    pub worktree_git: PathBuf,
    pub oid: Oid,
    pub old_log: Vec<u8>,
}

impl RenameLayout {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        let oid = commit(&git, "rename fixture", &[]);
        let linked = repo.path.join("linked");
        raw_git(&repo.path, &["worktree", "add", "--detach", linked.to_str().unwrap(), oid.as_str()], &RawGitOpts::default());
        let common = repo.path.join(".git");
        let worktree_git = common.join("worktrees/linked");
        fs::create_dir_all(common.join("mortar/locks")).unwrap();
        let old_log = format!("{{\"op_id\":\"old-op\",\"key\":\"old-key\",\"kind\":\"save\",\"actor\":\"old-actor\",\"reason\":\"old save\",\"at\":100,\"phase\":\"done\",\"moves\":[{{\"ref\":\"refs/mortar/a\",\"old\":null,\"new\":\"{oid}\"}}],\"result\":{{\"outcome\":\"moved\"}}}}\n").into_bytes();
        fs::write(common.join("mortar/oplog.jsonl"), &old_log).unwrap();
        fs::write(common.join("mortar/guard.json"), b"old guard\n").unwrap();
        for dir in [&common, &worktree_git] {
            for (name, value) in [("mortar-folder.json", "folder"), ("mortar-join.json", "join"), ("mortar-commit-files-pending", "pending")] {
                fs::write(dir.join(name), value).unwrap();
            }
        }
        for name in ["refs/mortar/a", "refs/mortar/nested/b", "refs/mortar-backup/saved"] {
            set_ref(&git, name, &oid);
        }
        Self { repo, git, common, worktree_git, oid, old_log }
    }

    pub fn refs(&self) -> String {
        let output = raw_git(&self.repo.path, &["for-each-ref", "--sort=refname", "--format=%(refname) %(objectname)", "refs/mortar/", "refs/mortar-backup/", "refs/wuji/", "refs/wuji-backup/"], &RawGitOpts::default());
        String::from_utf8(output.stdout).unwrap()
    }

    pub fn old_refs(&self) -> String {
        format!("refs/mortar-backup/saved {0}\nrefs/mortar/a {0}\nrefs/mortar/nested/b {0}\n", self.oid)
    }

    pub fn new_refs(&self) -> String {
        format!("refs/wuji-backup/saved {0}\nrefs/wuji/a {0}\nrefs/wuji/nested/b {0}\n", self.oid)
    }
}
