use crate::support::{script, OwnDir, CHILD_ENV};
use std::{ffi::OsString, fs, os::unix::fs::symlink, path::PathBuf, process::{Command, Output, Stdio}};
use testkit::real_git;

pub struct OldLayout {
    pub root: OwnDir,
    pub tmp: OwnDir,
    pub repo: PathBuf,
    pub common: PathBuf,
    pub worktree_git: PathBuf,
    pub path: OsString,
    pub oid: String,
}

impl OldLayout {
    pub const HOOKS: [&str; 2] = ["reference-transaction", "pre-push"];
    pub const FILES: [(&str, &str); 3] = [
        ("mortar-folder.json", "wuji-folder.json"),
        ("mortar-join.json", "wuji-join.json"),
        ("mortar-commit-files-pending", "wuji-commit-files-pending"),
    ];

    pub fn new() -> Self {
        let root = OwnDir::new();
        let tmp = OwnDir::new();
        let repo = root.0.join("repo");
        let bin = root.0.join("bin");
        fs::create_dir(&repo).unwrap();
        fs::create_dir(&bin).unwrap();
        let git = real_git();
        symlink(env!("CARGO_BIN_EXE_ccwuji"), bin.join("ccwuji")).unwrap();
        symlink(&git, bin.join("git")).unwrap();
        let path = std::env::join_paths([bin, git.parent().unwrap().to_path_buf(), PathBuf::from("/usr/bin"), PathBuf::from("/bin")]).unwrap();
        for dir in std::env::split_paths(&path) { assert!(!dir.join("mortar").exists()); }
        let common = repo.join(".git");
        let mut f = Self { root, tmp, repo, common, worktree_git: PathBuf::new(), path, oid: String::new() };
        f.git(&["init", "-q", "--initial-branch=main"]);
        f.git(&["config", "user.name", "Test"]);
        f.git(&["config", "user.email", "test@example.invalid"]);
        f.git(&["commit", "--allow-empty", "-qm", "base"]);
        f.oid = String::from_utf8(f.git(&["rev-parse", "HEAD"]).stdout).unwrap().trim().to_owned();
        let linked = f.root.0.join("linked");
        f.git(&["worktree", "add", "-q", "-b", "side", linked.to_str().unwrap()]);
        f.worktree_git = f.common.join("worktrees/linked");
        let init = f.run(&["--actor", "harness", "init", "--origin", "main", "--integration", "integration", "--remote", "origin"]);
        assert!(init.status.success(), "init: {init:?}");
        // Mirror mr 0.3.0's store, per-worktree files, refs and installed guard.
        fs::write(f.common.join("wuji/guard.json"), b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n").unwrap();
        fs::rename(f.common.join("wuji"), f.common.join("mortar")).unwrap();
        for dir in [&f.common, &f.worktree_git] {
            for (old, _) in Self::FILES { fs::write(dir.join(old), format!("old {old}\n")).unwrap(); }
        }
        for name in ["refs/mortar/snap/one", "refs/mortar-backup/saved"] {
            f.git(&["update-ref", name, &f.oid]);
        }
        // Hooks go last: every subsequent ref transaction would otherwise invoke mortar.
        for name in Self::HOOKS {
            script(&f.common.join("hooks").join(name), format!("#!/bin/sh\nexec mortar guard-hook {name} \"$@\"\n").as_bytes());
        }
        f
    }

    fn command(&self, program: &str, args: &[&str]) -> Output {
        Command::new(program).args(args).current_dir(&self.repo).env_clear().envs(CHILD_ENV)
            .env("PATH", &self.path).env("HOME", &self.root.0).env("USERPROFILE", &self.root.0)
            .env("TMPDIR", &self.tmp.0)
            .env("TMP", &self.tmp.0).env("TEMP", &self.tmp.0).env("GIT_CEILING_DIRECTORIES", &self.root.0)
            .stdin(Stdio::null()).output().unwrap()
    }
    pub fn git(&self, args: &[&str]) -> Output {
        let out = self.command("git", args);
        assert!(out.status.success(), "git {args:?}: {out:?}");
        out
    }
    pub fn run(&self, args: &[&str]) -> Output { self.command(env!("CARGO_BIN_EXE_ccwuji"), args) }
    pub fn refs(&self) -> String {
        String::from_utf8(self.git(&["for-each-ref", "--format=%(refname) %(objectname)", "refs/mortar", "refs/mortar-backup", "refs/wuji", "refs/wuji-backup"]).stdout).unwrap()
    }
}
