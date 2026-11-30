//! run_hook: run one commit hook and say whether it refused. It starts a process, so it has no unit tests;
//! tests/typed/commit_hooks.rs covers it: a refusal's exit code and separate stdout and stderr, a missing hook, one
//! with no execute bit and one executable by others only skipped, and the hook's argument, folder and environment.

use crate::hook_command::hook_command;
use crate::lossy_args::lossy_args;
use crate::spawn_refusal::spawn_refusal;
use crate::{Git, GitError, HookRefusal};
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Stdio;

/// Runs `<hooks>/<name> <args>` as hook_command builds it, with a null stdin. Skipped (Ok(None)), as git skips it, when
/// the path is not a regular file (after following a symlink) or this process may not execute it. git decides the
/// second with access(X_OK); std has no access call, so the kernel decides it here: starting the hook fails with
/// permission denied when this process lacks execute permission on it or search permission on a folder above it,
/// both of which access refuses too, and that failure is the skip. `folder` is one git has just run in, so changing
/// into it does not fail this way. They differ in two cases: a set-user-ID process, where access checks the real ids
/// and exec the effective ones (Mortar is not one), and a script whose interpreter this process may not execute,
/// which is skipped here where git would report that it could not run it. Exit 0 is Ok(None); any other
/// exit, or death by a signal, is Ok(Some) with the exit code and the hook's stdout and stderr in full. A hook that
/// cannot be started for any other reason, or waited on, is a refusal naming its path.
pub(crate) fn run_hook(
    git: &Git,
    hooks: &Path,
    name: &'static str,
    args: &[OsString],
    folder: &Path,
    index: &Path,
) -> Result<Option<HookRefusal>, GitError> {
    let hook = hooks.join(name);
    if !std::fs::metadata(&hook).is_ok_and(|meta| meta.is_file()) {
        return Ok(None);
    }
    let refuse = |err: std::io::Error| spawn_refusal(&hook, &lossy_args(args), &err);
    let child = match hook_command(git, &hook, args, folder, index)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(err) if err.kind() == ErrorKind::PermissionDenied => return Ok(None),
        Err(err) => return Err(refuse(err)),
    };
    // wait_with_output drains stdout and stderr together, so a hook that fills one pipe cannot stall on it.
    let output = child.wait_with_output().map_err(refuse)?;
    if output.status.success() {
        return Ok(None);
    }
    Ok(Some(HookRefusal {
        hook: name,
        code: output.status.code(),
        stdout: output.stdout,
        stderr: output.stderr,
    }))
}
