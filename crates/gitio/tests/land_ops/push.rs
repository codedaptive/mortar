//! Git::push_labelled to a local bare remote made inside the test repository: the label reaches the local pre-push
//! and the remote's pre-receive hook through ccvcslib, on a push and an atomic push, and with no label neither hook
//! sees one; an atomic push moves every ref or none; a remote that does not take atomic pushes is an error and moves
//! nothing. The remote's refs are read with plain git. The atomic tests set their starting refs with plain git; the
//! label test sets its refs with push_labelled.
use crate::fixture::{commit, repo, tree};
use crate::support::{raw_opts, GitRepo};
use gitio::{Git, Oid, OperationLabel, PushLease, PushOutcome, PushRefusal, PushRef};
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
    hook(&local.path.join(".git/hooks"), "pre-push", &format!("printf '%s\\n' \"$WUJI_OP\" >> '{}'\n", local_seen.display()));
    hook(&bare.repo.join("hooks"), "pre-receive", &format!("printf '%s\\n' \"$WUJI_OP\" >> '{}'\n", remote_seen.display()));
    let label = OperationLabel { name: "WUJI_OP".into(), value: "op-123".into() };
    for (refname, label, atomic, expected) in [
        ("refs/heads/labelled", Some(&label), false, "op-123\n"),
        ("refs/heads/unlabelled", None, false, "\n"),
        ("refs/heads/atomic-labelled", Some(&label), true, "op-123\n"),
    ] {
        fs::write(&local_seen, "").unwrap();
        fs::write(&remote_seen, "").unwrap();
        let refs = [PushRef { refname: refname.into(), new: Some(first.clone()), lease: PushLease::Unleased }];
        let outcomes = local.git.push_labelled(remote, &refs, label, atomic).unwrap();
        assert_eq!(outcomes, vec![PushOutcome::Pushed], "{refname}");
        assert_eq!(on_remote(&bare, refname), Some(first.clone()), "{refname}");
        assert_eq!(fs::read_to_string(&local_seen).unwrap(), expected, "local: {refname}");
        assert_eq!(fs::read_to_string(&remote_seen).unwrap(), expected, "remote: {refname}");
    }
}

/// A local repository with a bare remote inside it holding `refs/heads/a` and `refs/heads/b` at its first commit, set
/// with plain git; answers the repository, the remote, the first commit and a second one on top of it.
fn remote_with_two_refs() -> (GitRepo, Git, Oid, Oid) {
    let local = repo();
    let path = local.path.join("remote.git");
    raw_git(&local.git.repo, &["init", "-q", "--bare", path.to_str().unwrap()], &raw_opts());
    let first = commit(&local.git, &tree(&local.git, &[("a", b"1\n")]), &[], "first\n");
    let second = commit(&local.git, &tree(&local.git, &[("a", b"2\n")]), std::slice::from_ref(&first), "second\n");
    for name in ["refs/heads/a", "refs/heads/b"] {
        let spec = format!("{}:{name}", first.as_str());
        raw_git(&local.git.repo, &["push", "-q", path.to_str().unwrap(), &spec], &raw_opts());
    }
    (local, Git::new(&path), first, second)
}

#[test]
fn atomic_push_labelled_moves_every_ref_or_none() {
    let stale = PushRefusal::StaleLease;
    let atomic_failed = PushRefusal::Other("atomic push failed".into());
    // Each row: whether b's lease names the second commit (stale: the remote holds the first), the outcomes for a
    // then b, and whether both refs move to the second commit. a's lease is always good.
    for (case, b_at_second, expected, moved) in [
        ("good leases", false, vec![PushOutcome::Pushed, PushOutcome::Pushed], true),
        ("b stale", true, vec![PushOutcome::Refused(atomic_failed), PushOutcome::Refused(stale)], false),
    ] {
        let (local, bare, first, second) = remote_with_two_refs();
        let b_lease = if b_at_second { second.clone() } else { first.clone() };
        let refs = [
            PushRef { refname: "refs/heads/a".into(), new: Some(second.clone()), lease: PushLease::At(first.clone()) },
            PushRef { refname: "refs/heads/b".into(), new: Some(second.clone()), lease: PushLease::At(b_lease) },
        ];
        let remote = bare.repo.to_str().unwrap();
        assert_eq!(local.git.push_labelled(remote, &refs, None, true).unwrap(), expected, "{case}");
        let held = if moved { &second } else { &first };
        for name in ["refs/heads/a", "refs/heads/b"] {
            assert_eq!(on_remote(&bare, name).as_ref(), Some(held), "{case}: {name}");
        }
    }
}

#[test]
fn atomic_push_labelled_to_a_remote_without_atomic_is_an_error_and_moves_nothing() {
    let (local, bare, first, second) = remote_with_two_refs();
    raw_git(&bare.repo, &["config", "receive.advertiseAtomic", "false"], &raw_opts());
    let refs = [PushRef { refname: "refs/heads/a".into(), new: Some(second), lease: PushLease::At(first.clone()) }];
    let err = local.git.push_labelled(bare.repo.to_str().unwrap(), &refs, None, true).unwrap_err();
    assert!(err.stderr.contains("does not support --atomic push"), "{err:?}");
    assert_eq!(on_remote(&bare, "refs/heads/a"), Some(first));
}
