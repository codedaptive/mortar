use crate::{cid::CID, hook_bin::hook_bin, refs::refs, support::{raw, Fixture, CHILD_ENV}};
use gitio::{Git, Oid};
use oplog::{WUJI_CHANGE_ID_KEY, WUJI_SQUASH_OF_KEY, WUJI_ZONE_KEY};
use std::{ffi::OsString, io::Write, path::PathBuf, process::{Command, Output, Stdio}};
use testkit::{path_with_first, real_git};

/// `env` is what the guard's git and ccwuji children get beside CHILD_ENV: a PATH with hook_bin's `ccwuji` (this build)
/// first, so the installed hooks' `exec ccwuji` runs it, and any variable a test adds (WUJI_OP).
pub struct Guard { pub f: Fixture, pub new: Oid, pub origin: PathBuf, pub other: PathBuf, pub env: Vec<(OsString, OsString)> }
impl Guard {
    pub fn new() -> Self {
        let f = Fixture::new();
        let new = f.commit(&f.base, &[("src/file", b"guarded published work\n")],
            &format!(
                "guard fixture\n\n{WUJI_CHANGE_ID_KEY}: {CID}\n{WUJI_ZONE_KEY}: core\n{WUJI_SQUASH_OF_KEY}: {}\n",
                f.base
            ));
        let origin = f.root.join("origin.git"); let other = f.root.join("other.git");
        for path in [&origin, &other] {
            raw(&f.git, &["init", "--bare", "--initial-branch=main", path.to_str().unwrap()]);
            raw(&f.git, &["push", path.to_str().unwrap(), &format!("{}:refs/heads/main", f.base)]);
        }
        raw(&f.git, &["remote", "add", "origin", origin.to_str().unwrap()]);
        raw(&f.git, &["remote", "add", "other", other.to_str().unwrap()]);
        raw(&f.git, &["update-ref", "refs/heads/integration", f.base.as_str()]);
        let env = vec![("PATH".into(), path_with_first(&hook_bin(&f.root)))];
        // Actual product installer and its untouched executable hook scripts, not a fake hook.
        land::guard_install(&f.git, &refs()).unwrap();
        Self { f, new, origin, other, env }
    }
    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(real_git());
        cmd.arg("-C").arg(&self.f.git.repo).args(args).env_clear().envs(CHILD_ENV).envs(self.env.iter().cloned())
            .env("HOME", &self.f.root).env("USERPROFILE", &self.f.root).env("TMPDIR", &self.f.tmp.0)
            .env("TMP", &self.f.tmp.0).env("TEMP", &self.f.tmp.0).stdin(Stdio::null())
            .stdout(Stdio::piped()).stderr(Stdio::piped());
        cmd
    }
    pub fn output(&self, args: &[&str]) -> Output { self.command(args).output().unwrap() }
    pub fn remote(&self, other: bool) -> Option<Oid> {
        Git::new(if other { &self.other } else { &self.origin }).read_ref("refs/heads/main").unwrap()
    }
    pub fn branches(&self) -> Vec<u8> { raw(&self.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]) }
    pub fn hook(&self, words: &[&str], input: &[u8]) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
        cmd.current_dir(&self.f.git.repo).args(words).env_clear().envs(CHILD_ENV).envs(self.env.iter().cloned())
            .env("HOME", &self.f.root).env("USERPROFILE", &self.f.root).env("TMPDIR", &self.f.tmp.0)
            .env("TMP", &self.f.tmp.0).env("TEMP", &self.f.tmp.0).stdin(Stdio::piped())
            .stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd.spawn().unwrap(); child.stdin.take().unwrap().write_all(input).unwrap();
        child.wait_with_output().unwrap()
    }
    /// `ccwuji <words>` in the main repository: the fixture's ccwuji child with this guard's env.
    pub fn ccwuji(&self, words: &[&str]) -> Output {
        self.f.command(&self.f.git.repo, words).envs(self.env.iter().cloned()).output().unwrap()
    }
    pub fn no_move(&self, before: &[u8], output: Output, reason: &str) {
        assert!(!output.status.success(), "guard must refuse: {output:?}");
        // Git forwards pre-push's report on stdout, but transaction-hook reports may be in stderr.
        let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        assert!(text.contains(reason), "{output:?}");
        assert_eq!(self.branches(), before); assert_eq!(self.remote(false), Some(self.f.base.clone()));
    }
}
