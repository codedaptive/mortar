//! A disposable repository and independently specified guard hook bytes.

use gitio::Git;
use land::LandRefs;
use std::path::PathBuf;
use testkit::{raw_git, RawGitOpts, TestRepo};

pub const NAMES: [&str; 2] = ["reference-transaction", "pre-push"];
pub const OLD: [&[u8]; 2] = [
    b"#!/bin/sh\nexec mortar guard-hook reference-transaction \"$@\"\n",
    b"#!/bin/sh\nexec mortar guard-hook pre-push \"$@\"\n",
];
pub const NEW: [&[u8]; 2] = [
    b"#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n",
    b"#!/bin/sh\nexec ccwuji guard-hook pre-push \"$@\"\n",
];
pub const USER: &[u8] = b"#!/bin/sh\necho user\n";

pub struct Fixture {
    pub repo: TestRepo,
    pub git: Git,
    pub hooks: PathBuf,
}

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let hooks = repo.path.join("custom-hooks");
        std::fs::create_dir(&hooks).unwrap();
        raw_git(&repo.path, &["config", "--local", "core.hooksPath", hooks.to_str().unwrap()], &RawGitOpts::default());
        let git = Git::new(&repo.path);
        Self { repo, git, hooks }
    }

    pub fn path(&self, index: usize) -> PathBuf {
        self.hooks.join(NAMES[index])
    }

    pub fn write(&self, index: usize, bytes: &[u8]) {
        std::fs::write(self.path(index), bytes).unwrap();
    }

    pub fn read(&self, index: usize) -> Option<Vec<u8>> {
        match std::fs::read(self.path(index)) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => panic!("reading hook: {error}"),
        }
    }
}

pub fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}
