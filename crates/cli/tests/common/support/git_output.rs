//! git_output: one git child in a throwaway repository, for fixtures that build repositories with git itself.
use super::CHILD_ENV;
use std::{io::Write, path::Path, process::{Command, Output, Stdio}};

/// Git variables a hook or an outer git may have set, which would point the child at another repository or index.
const INHERITED: [&str; 6] = [
    "GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX", "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

/// `git -C <repo> <args>` with CHILD_ENV, `index` as its GIT_INDEX_FILE and `stdin` as its input. The status is the
/// caller's to check (`stdout_ok`).
pub fn git_output(repo: &Path, args: &[&str], index: Option<&Path>, stdin: Option<&[u8]>) -> Output {
    let mut command = Command::new("git");
    command.arg("-C").arg(repo).args(args).envs(CHILD_ENV).env("LC_ALL", "C").env("GIT_TERMINAL_PROMPT", "0")
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    for name in INHERITED { command.env_remove(name); }
    if let Some(index) = index { command.env("GIT_INDEX_FILE", index); }
    let mut child = command.spawn().unwrap();
    if let Some(bytes) = stdin { child.stdin.take().unwrap().write_all(bytes).unwrap(); }
    child.wait_with_output().unwrap()
}
