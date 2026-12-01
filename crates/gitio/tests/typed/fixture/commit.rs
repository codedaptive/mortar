use crate::support::raw_opts;
use gitio::{Git, Oid};
use testkit::{raw_git, RawGitOpts};

/// Raw git fixture construction, independent of Git::commit_tree.
pub fn commit(git: &Git, tree: &Oid, parents: &[Oid], message: &str) -> Oid {
    let mut args = vec!["commit-tree".to_string(), tree.as_str().to_string()];
    for parent in parents {
        args.extend(["-p".into(), parent.as_str().into()]);
    }
    let output = raw_git(&git.repo, &args, &RawGitOpts { stdin: Some(message.as_bytes().to_vec()), ..raw_opts() });
    Oid::parse(String::from_utf8(output.stdout).unwrap().trim_end()).unwrap()
}
