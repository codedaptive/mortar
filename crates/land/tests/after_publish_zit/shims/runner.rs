//! runner answers git's replay probe as installed or as unavailable, as written into its script.

use super::child_git::child_git;
use super::in_child::in_child;
use super::shim_folder::shim_folder;
use super::write_outcome::write_outcome;
use crate::fixture::Fixture;
use std::path::PathBuf;
use testkit::write_git_path_shim;

/// The folder of a `git` that answers git's replay probe (`git replay -h`) as unavailable when `fallback`, else runs
/// real git as installed; checked, in a child, to answer the probe as asked. None, with a note, when `fallback` is
/// false and this git has no native replay: that arm cannot run here, and the forced-fallback arm still does.
pub fn runner(fx: &Fixture, fallback: bool) -> Option<PathBuf> {
    if !fallback && !fx.git.replay_available().unwrap() {
        eprintln!("git's native replay is unavailable here; only the forced-fallback arm runs");
        return None;
    }
    // Only the capability probe is overridden; every other run, native replay included, is the real git.
    // The probe answers as a git without replay does: that message on stderr and exit 1.
    let probe: &[u8] = if fallback {
        b"if has_arg replay \"$@\" && has_arg -h \"$@\"; then\n\
          printf \"git: 'replay' is not a git command. See 'git --help'.\\n\" >&2\n\
          exit 1\n\
          fi\n"
    } else {
        b""
    };
    let folder = shim_folder(fx, "replay-shim");
    write_git_path_shim(&folder, &[probe, b"exec \"$real_git\" \"$@\"\n"].concat()).unwrap();
    let answer = in_child(fx, &folder, "shims::runner::replay_probe_worker", &[]);
    assert_eq!(answer, (!fallback).to_string(), "the shim must answer the replay probe as asked");
    Some(folder)
}

#[test]
#[ignore = "child entry point: runner's replay probe under its PATH shim"]
fn replay_probe_worker() {
    write_outcome(child_git().replay_available().unwrap().to_string());
}
