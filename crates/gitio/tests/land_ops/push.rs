//! Git::push_labelled to a local bare remote made inside the test repository: the label reaches the local pre-push
//! and the remote's pre-receive hook through ccvcslib, and with no label neither hook sees one. The pushed ref is
//! checked against the remote's refs read with plain git.
use crate::fixture::{commit, repo, tree};
use crate::support::raw_opts;
use gitio::{Git, Oid, OperationLabel, PushLease, PushOutcome, PushRef};
use std::fs;
// Unix only: an exec bit; git for Windows runs a #!/bin/sh hook with its own sh without one.
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use testkit::{raw_git, raw_git_output};

/// The remote's value of `refname` read with plain git; None when rev-parse answers exit 1 (no such ref).
fn on_remote(bare: &Git, refname: &str) -> Option<Oid> {
    let out = raw_git_output(&bare.repo, &["rev-parse", "--verify", "--quiet", refname], &raw_opts());
    match out.status.code() {
        Some(0) => Some(Oid::parse(String::from_utf8(out.stdout).unwrap().trim_end()).unwrap()),
        Some(1) => None,
        code => panic!("rev-parse {refname} exited {code:?}: {}", String::from_utf8_lossy(&out.stderr)),
    }
}

fn hook(dir: &Path, name: &str, body: &str) {
    fs::create_dir_all(dir).unwrap();
    let path = dir.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
    // Unix only: an exec bit; git for Windows runs a #!/bin/sh hook with its own sh without one.
    #[cfg(unix)]
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn push_labelled_passes_the_label_to_local_and_remote_hooks() {
    let local = repo();
    let path = local.path.join("remote.git");
    raw_git(&local.git.repo, &["init", "-q", "--bare", path.to_str().unwrap()], &raw_opts());
    let first = commit(&local.git, &tree(&local.git, &[("a", b"1\n")]), &[], "first\n");
    let bare = Git::new(&path);
    let remote = path.to_str().unwrap();
    let local_seen = local.path.join("local-label");
    let remote_seen = local.path.join("remote-label");
    hook(&local.path.join(".git/hooks"), "pre-push", &format!("printf '%s\\n' \"$MORTAR_OP\" >> '{}'\n", local_seen.display()));
    hook(&bare.repo.join("hooks"), "pre-receive", &format!("printf '%s\\n' \"$MORTAR_OP\" >> '{}'\n", remote_seen.display()));
    let label = OperationLabel { name: "MORTAR_OP".into(), value: "op-123".into() };
    for (refname, label, expected) in [
        ("refs/heads/labelled", Some(&label), "op-123\n"),
        ("refs/heads/unlabelled", None, "\n"),
    ] {
        fs::write(&local_seen, "").unwrap();
        fs::write(&remote_seen, "").unwrap();
        let refs = [PushRef { refname: refname.into(), new: Some(first.clone()), lease: PushLease::Unleased }];
        assert_eq!(local.git.push_labelled(remote, &refs, label).unwrap(), vec![PushOutcome::Pushed], "{refname}");
        assert_eq!(on_remote(&bare, refname), Some(first.clone()), "{refname}");
        assert_eq!(fs::read_to_string(&local_seen).unwrap(), expected, "local: {refname}");
        assert_eq!(fs::read_to_string(&remote_seen).unwrap(), expected, "remote: {refname}");
    }
}
