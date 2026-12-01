use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use gitio::{OperationLabel, RefUpdate, UpdateRefsOutcome};
use std::fs;
// Unix only: an exec bit; git for Windows runs a #!/bin/sh hook with its own sh without one.
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use testkit::raw_git;

fn install_hook(repo: &Path) {
    let hook = repo.join(".git/hooks/reference-transaction");
    fs::write(&hook, format!("#!/bin/sh\nprintf '%s %s\\n' \"$1\" \"$MORTAR_OP\" >> '{}'\n", repo.join("labels-seen").display())).unwrap();
    // Unix only: an exec bit; git for Windows runs a #!/bin/sh hook with its own sh without one.
    #[cfg(unix)]
    fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn update_refs_labelled_passes_the_label_only_to_its_git_run() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[]), &[], "base\n");
    install_hook(&r.path);
    let label = OperationLabel { name: "MORTAR_OP".into(), value: "op-123".into() };
    for (refname, label, expected) in [
        ("refs/heads/labelled", Some(&label), "committed op-123"),
        ("refs/heads/unlabelled", None, "committed "),
    ] {
        fs::write(r.path.join("labels-seen"), "").unwrap();
        let update = RefUpdate { refname: refname.into(), new: base.clone(), old: None };
        assert_eq!(r.git.update_refs_labelled(&[update], label).unwrap(), UpdateRefsOutcome::Updated, "{refname}");
        let seen = fs::read_to_string(r.path.join("labels-seen")).unwrap();
        assert!(seen.lines().any(|line| line == expected), "{refname}: {seen:?}");
    }
}

#[test]
fn put_on_branch_passes_the_label_to_the_reference_transaction_hook() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[]), &[], "base\n");
    set_ref(&r.git, "refs/heads/feature", &base);
    let folder = r.path.join("linked");
    raw_git(&r.git.repo, &["worktree", "add", "--detach", folder.to_str().unwrap(), base.as_str()], &raw_opts());
    install_hook(&r.path);
    let label = OperationLabel { name: "MORTAR_OP".into(), value: "op-123".into() };
    r.git.put_on_branch(&folder, "refs/heads/feature", Some(&label)).unwrap();
    let seen = fs::read_to_string(r.path.join("labels-seen")).unwrap();
    assert!(seen.lines().any(|line| line == "committed op-123"), "{seen:?}");
}
