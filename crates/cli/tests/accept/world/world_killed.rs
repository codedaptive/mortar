//! Runs a program in the world under testkit's PATH kill shim. Real processes and a real SIGKILL: the shell step
//! (steps/shell.rs) kills a shell at an update-ref, before and after, on every drive.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use testkit::{run_with_kill_gate, write_git_path_kill_shim, KillPoint};

use super::{Crash, Ran, World};

static NEXT: AtomicU32 = AtomicU32::new(0);

impl World {
    /// `program <args>` in `cwd`, killed by SIGKILL at the first git it runs with an `update-ref` argument, `crash`
    /// deciding whether that update-ref runs first. The shim kills its parent, so `program` must start that git
    /// itself. Its PATH is the shim folder, then the world's PATH, so `mr` and `mortar` resolve by name. The child is
    /// reaped before this returns, with no timers. Its Ran shows signal 9 when it was killed, or how it ended when it
    /// never reached an update-ref.
    pub fn killed(&self, cwd: &Path, program: &Path, args: &[&str], crash: Crash) -> io::Result<Ran> {
        let dir = self.root.join(format!("kill-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
        let bin = dir.join("bin");
        fs::create_dir_all(&bin)?;
        let point = match crash {
            Crash::Before => KillPoint::Before,
            Crash::After => KillPoint::After,
        };
        write_git_path_kill_shim(&bin, 1, point)?;
        let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&self.path)))
            .map_err(io::Error::other)?;
        let mut command = self.command(program, cwd);
        command.args(args).env("PATH", path);
        // Passes TESTKIT_REAL_GIT on to the command, whose environment is cleared, when this process has it.
        if let Some(real_git) = std::env::var_os("TESTKIT_REAL_GIT") {
            command.env("TESTKIT_REAL_GIT", real_git);
        }
        run_with_kill_gate(&mut command, &dir).map(Ran::from_output)
    }
}
