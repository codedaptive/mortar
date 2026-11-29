use gitio::{Git, Oid};
use std::process::Output;
use testkit::{raw_git, RawGitOpts};

/// Builds a real commit with the exact parents supplied by the test, without touching refs or the index. Author and
/// committer come from the repository's own config (TestRepo sets one identity) and both dates are fixed in the
/// run's environment, and the tree is always the empty one, so the same label and parents give the same commit id
/// in a repository of the same object format.
pub fn commit(git: &Git, label: &str, parents: &[&Oid]) -> Oid {
    let tree = oid(raw_git(&git.repo, &["mktree"], &RawGitOpts { stdin: Some(Vec::new()), ..RawGitOpts::default() }));
    let mut args = vec!["commit-tree", tree.as_str()];
    for parent in parents {
        args.extend(["-p", parent.as_str()]);
    }
    args.extend(["-m", label]);
    let date = "2000-01-01T00:00:00+00:00";
    let env = ["GIT_AUTHOR_DATE", "GIT_COMMITTER_DATE"].map(|name| (name.into(), date.into())).to_vec();
    oid(raw_git(&git.repo, &args, &RawGitOpts { env, ..RawGitOpts::default() }))
}

fn oid(output: Output) -> Oid {
    Oid::parse(String::from_utf8(output.stdout).unwrap().trim()).unwrap()
}
