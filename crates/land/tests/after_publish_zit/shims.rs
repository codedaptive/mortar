//! The after_publish ZITs' git shims: each a `git` in its own folder in the fixture repository's .git that runs the
//! real git, put first on a child's PATH; the land calls that must see it run in that child (after_publish_in_child),
//! since git is found on PATH once per process. runner answers git's replay probe as installed or as unavailable, as
//! written into its script; tracer logs every git argument list to a file beside itself.

use crate::fixture::{refs, zone, Fixture, ACTOR};
use gitio::Git;
use land::after_publish;
use std::path::{Path, PathBuf};
use testkit::{path_with_first, test_child, write_git_path_shim};

/// Separates one logged argument from the next: a byte no git argument in these cases holds.
const SEPARATOR: char = '\u{1f}';

/// The folder of a `git` that answers git's replay probe (`git replay -h`) as unavailable when `fallback`, else runs
/// real git as installed; checked, in a child, to answer the probe as asked. None, with a note, when `fallback` is
/// false and this git has no native replay: that arm cannot run here, and the forced-fallback arm still does.
pub fn runner(fx: &Fixture, fallback: bool) -> Option<PathBuf> {
    if !fallback && !fx.git.replay_available().unwrap() {
        eprintln!("git's native replay is unavailable here; only the forced-fallback arm runs");
        return None;
    }
    // Only the capability probe is overridden; every other run, native replay included, is the real git.
    let probe: &[u8] = if fallback {
        b"if has_arg replay \"$@\" && has_arg -h \"$@\"; then\n\
          printf 'forced unavailable replay\\n' >&2\n\
          exit 129\n\
          fi\n"
    } else {
        b""
    };
    let folder = shim_folder(fx, "replay-shim");
    write_git_path_shim(&folder, &[probe, b"exec \"$real_git\" \"$@\"\n"].concat()).unwrap();
    let answer = in_child(fx, &folder, "shims::replay_probe_worker", &[]);
    assert_eq!(answer, (!fallback).to_string(), "the shim must answer the replay probe as asked");
    Some(folder)
}

/// The folder of a `git` that appends every run's argument list, one run per line, to the log it answers with, a
/// file beside it.
pub fn tracer(fx: &Fixture) -> (PathBuf, PathBuf) {
    let folder = shim_folder(fx, "trace-shim");
    let script = b"log=\"${0%/*}/git-calls\"\n\
        printf '%s\\037' \"$@\" >>\"$log\"\n\
        printf '\\n' >>\"$log\"\n\
        exec \"$real_git\" \"$@\"\n";
    write_git_path_shim(&folder, script).unwrap();
    let log = folder.join("git-calls");
    (folder, log)
}

/// The argument lists tracer logged, one per run in run order; empty when nothing ran.
pub fn traced_calls(log: &Path) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let call = |line: &str| line.split_terminator(SEPARATOR).map(str::to_string).collect();
    text.lines().map(call).collect()
}

/// after_publish(`published`, others=`others`, none with open requests) on the fixture repository, run in a child
/// whose PATH has the shim in `folder` first; the moves' Debug text.
pub fn after_publish_in_child(fx: &Fixture, folder: &Path, published: &str, others: &[&str]) -> String {
    let zones = [("MORTAR_TEST_ZONE", published.to_string()), ("MORTAR_TEST_OTHERS", others.join(","))];
    in_child(fx, folder, "shims::after_publish_worker", &zones)
}

/// An empty folder `name` in the fixture repository's .git.
fn shim_folder(fx: &Fixture, name: &str) -> PathBuf {
    let folder = fx.common.join(name);
    std::fs::create_dir(&folder).unwrap();
    folder
}

/// Runs the ignored test `entry` in a child with `folder` first on its PATH, the fixture repository and an outcome
/// file in `folder` named to it, plus `env`; checked to succeed; what it wrote to the outcome file.
fn in_child(fx: &Fixture, folder: &Path, entry: &str, env: &[(&str, String)]) -> String {
    let outcome = folder.join("outcome");
    let output = test_child(entry)
        .unwrap()
        .env("PATH", path_with_first(folder))
        .env("MORTAR_TEST_REPO", &fx.git.repo)
        .env("MORTAR_TEST_OUTCOME", &outcome)
        .envs(env.iter().map(|(name, value)| (name, value)))
        .output()
        .unwrap();
    let (stdout, stderr) = (String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(output.status.success(), "child {entry}: {}\nstdout:\n{stdout}\nstderr:\n{stderr}", output.status);
    let answer = std::fs::read_to_string(&outcome).unwrap();
    std::fs::remove_file(&outcome).unwrap();
    answer
}

/// The child's git: the fixture repository's, git found on the child's PATH.
fn child_git() -> Git {
    Git::new(std::env::var_os("MORTAR_TEST_REPO").unwrap())
}

fn write_outcome(answer: String) {
    std::fs::write(std::env::var_os("MORTAR_TEST_OUTCOME").unwrap(), answer).unwrap();
}

#[test]
#[ignore = "child entry point: runner's replay probe under its PATH shim"]
fn replay_probe_worker() {
    write_outcome(child_git().replay_available().unwrap().to_string());
}

#[test]
#[ignore = "child entry point: after_publish under a PATH shim"]
fn after_publish_worker() {
    let var = |name| std::env::var(name).unwrap();
    let others: Vec<_> = var("MORTAR_TEST_OTHERS").split_terminator(',').map(|name| zone(name, vec![])).collect();
    let moves = after_publish(&child_git(), &refs(), &zone(&var("MORTAR_TEST_ZONE"), vec![]), &others, ACTOR);
    write_outcome(format!("{:?}", moves.unwrap()));
}
