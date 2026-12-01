use crate::support::raw_opts;
use gitio::{Git, Oid};
use testkit::{raw_git, RawGitOpts};

/// Build an oracle tree through raw git and a fixture-only index, never a typed operation.
pub fn tree(git: &Git, files: &[(&str, &[u8])]) -> Oid {
    let mut opts = raw_opts();
    opts.env.push(("GIT_INDEX_FILE".into(), git.repo.join(".git/typed-fixture-index").into_os_string()));
    raw_git(&git.repo, &["read-tree", "--empty"], &opts);
    for (path, contents) in files {
        let written = raw_git(&git.repo, &["hash-object", "-w", "--stdin"], &RawGitOpts {
            stdin: Some(contents.to_vec()), ..raw_opts()
        });
        let oid = String::from_utf8(written.stdout).unwrap();
        raw_git(&git.repo, &["update-index", "--add", "--cacheinfo", "100644", oid.trim_end(), path], &opts);
    }
    let written = raw_git(&git.repo, &["write-tree"], &opts);
    Oid::parse(String::from_utf8(written.stdout).unwrap().trim_end()).unwrap()
}
