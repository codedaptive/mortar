//! Runs a program in the world under testkit's PATH kill shim. Real processes and a real SIGKILL: the shell step
//! (steps/shell.rs) kills a shell at an update-ref, before and after, on every drive.

use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

use testkit::KillPoint;

use super::{Crash, Ran, World};

static NEXT: AtomicU32 = AtomicU32::new(0);

impl World {
    /// `program <args>` in `cwd`, killed by SIGKILL at the first git it runs with an `update-ref` argument, `crash`
    /// deciding whether that update-ref runs first. The shim kills its parent, so `program` must start that git itself.
    /// Its PATH is the shim folder, then the world's PATH, so `ccwuji`, for the program and the guard hooks, resolves by name. The
    /// child is reaped before this returns, with no timers. Its Ran shows signal 9 when it was killed, or how it ended
    /// when it never reached an update-ref. On Windows, which has no shim script and no signal, it is an Unsupported
    /// error.
    pub fn killed(&self, cwd: &Path, program: &Path, args: &[&str], crash: Crash) -> io::Result<Ran> {
        let dir = self.root.join(format!("kill-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
        let bin = dir.join("bin");
        fs::create_dir_all(&bin)?;
        let point = match crash {
            Crash::Before => KillPoint::Before,
            Crash::After => KillPoint::After,
        };
        let path = std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(&self.path)))
            .map_err(io::Error::other)?;
        let mut command = self.command(program, cwd);
        command.args(args).env("PATH", path);
        // Passes TESTKIT_REAL_GIT on to the command, whose environment is cleared, when this process has it.
        if let Some(real_git) = std::env::var_os("TESTKIT_REAL_GIT") {
            command.env("TESTKIT_REAL_GIT", real_git);
        }
        run_under_kill_shim(&bin, point, &mut command, &dir).map(Ran::from_output)
    }
}

// A git shim script and a signal: testkit's kill shim is a #!/bin/sh script that must run as `git`, and it ends
// its parent by SIGKILL.
#[cfg(unix)]
fn run_under_kill_shim(bin: &Path, point: KillPoint, command: &mut Command, dir: &Path) -> io::Result<Output> {
    testkit::write_git_path_kill_shim(bin, 1, point)?;
    testkit::run_with_kill_gate(command, dir)
}

// A git shim script and a signal: Windows has neither, so the drive's kill cases (Mac only) cannot run there.
#[cfg(not(unix))]
fn run_under_kill_shim(_bin: &Path, _point: KillPoint, _command: &mut Command, _dir: &Path) -> io::Result<Output> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "the kill shim is a #!/bin/sh git that kills by signal: Unix only"))
}
