//! A child command in the world. Real processes: the shell step (steps/shell.rs) runs git and `ccwuji` through it on
//! every drive.

use std::path::Path;
use std::process::{Command, Stdio};

use super::{world_env, World};

impl World {
    /// `program` in `cwd` with only the world's environment (PATH the world's `path`, so every child and every guard
    /// hook finds cargo's built `ccwuji`; HOME and USERPROFILE the root; TMPDIR, TMP and TEMP the world's `tmp`; no
    /// global or system git config), stdin closed, stdout and stderr captured. A bare name such as `ccwuji` is looked up on
    /// that PATH.
    pub fn command(&self, program: &Path, cwd: &Path) -> Command {
        let mut command = Command::new(program);
        command
            .env_clear()
            .envs(world_env(&self.root, self.tmp.path(), &self.path))
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }
}
