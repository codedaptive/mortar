use crate::support::{run, tree_names, write, Fixture};
use snapshot::{save, save_from_snapshot, snapshot_folder, DEFAULT_SIZE_CAP};
// Unix only: these serve the hook tests below; hook_script writes the hook with testkit's write_git_shim,
// which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
use {crate::support::hook_script, snapshot::SaveError, std::fs};

// Unix only: this serves the refusing_save_case hook test below; hook_script writes the hook with testkit's
// write_git_shim, which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
fn commits(f: &Fixture) -> usize {
    let objects = run(&f.git, &["cat-file", "--batch-all-objects", "--batch-check=%(objecttype)"]);
    std::str::from_utf8(&objects).unwrap().lines().filter(|line| *line == "commit").count()
}

fn assert_trailers(message: &str, id: &str) {
    for expected in [
        format!("Wuji-Change-Id: {id}"),
        "Wuji-Request: request-17".into(),
        "Wuji-Zone: snapshot-zone".into(),
    ] {
        let key = expected.split_once(':').unwrap().0;
        let lines: Vec<_> = message.lines().filter(|line| line.starts_with(&format!("{key}:"))).collect();
        assert_eq!(lines, [expected.as_str()]);
    }
}

#[test]
fn save_first_commit_has_trailers_and_clean_status() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"first change\n");
    let saved = save(&f.repo.path, &f.target, "First save", &[], DEFAULT_SIZE_CAP, &snapshot::SaveRule::default()).unwrap();
    assert!(saved.written);
    let info = f.git.commit_info(&saved.commit).unwrap();
    assert_eq!(info.parents, vec![f.head.clone()]);
    assert_eq!(info.message.lines().next(), Some("First save"));
    assert_trailers(&info.message, saved.change_id.as_ref().unwrap().as_str());
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(saved.commit));
    assert!(run(&f.git, &["status", "--porcelain=v1", "-z"]).is_empty());
}

#[test]
fn save_excludes_folder_names_at_any_depth() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"changed\n");
    write(&f.repo.path, "gen/out", b"excluded\n");
    write(&f.repo.path, "nested/gen/out", b"excluded\n");
    write(&f.repo.path, "gen2/out", b"included\n");
    let saved = save(&f.repo.path, &f.target, "Save exclusions", &["gen".into()], DEFAULT_SIZE_CAP, &snapshot::SaveRule::default()).unwrap();
    assert_eq!(tree_names(&f.git, &saved.tree), ["gen2/out", "root.txt"]);
}

// Unix only: hook_script writes the hook with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
macro_rules! refusing_save_case {
    ($name:ident, $hook:literal) => {
        #[test]
        fn $name() {
            let f = Fixture::new(&[]);
            write(&f.repo.path, "root.txt", b"refused change\n");
            hook_script(&f, $hook, b"printf 'out-text\\n'\nprintf 'err-text\\n' >&2\nexit 3\n");
            let index = fs::read(f.common.join("index")).unwrap();
            let before_commits = commits(&f);
            assert_eq!(f.git.read_ref(&f.refname).unwrap(), None);
            match save(&f.repo.path, &f.target, "Refused save", &[], DEFAULT_SIZE_CAP, &snapshot::SaveRule::default()) {
                Err(SaveError::HookRefused(r)) => {
                    assert_eq!((r.hook, r.code, r.output.as_str()), ($hook, 3, "out-text\nerr-text\n"));
                }
                other => panic!("expected hook refusal, got {other:?}"),
            }
            assert_eq!(f.git.read_ref("refs/heads/main").unwrap(), Some(f.head.clone()));
            assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
            assert_eq!(fs::read(f.common.join("index")).unwrap(), index);
            assert!(f.git.read_ref(&f.refname).unwrap().is_some());
            assert_eq!(commits(&f), before_commits + 1, "only the snapshot commit was written");
        }
    };
}
// Unix only: hook_script writes the hook with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
refusing_save_case!(save_refusing_commit_msg, "commit-msg");

// Unix only: hook_script writes the hook with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
#[test]
fn save_restores_dropped_trailers_and_reuses_change_id() {
    let f = Fixture::new(&[]);
    hook_script(&f, "commit-msg", b"head -n 1 \"$1\" > \"$1.new\"\nmv \"$1.new\" \"$1\"\n");
    write(&f.repo.path, "root.txt", b"first change\n");
    let first = save(&f.repo.path, &f.target, "First save", &[], DEFAULT_SIZE_CAP, &snapshot::SaveRule::default()).unwrap();
    let id = first.change_id.clone().unwrap();
    let info = f.git.commit_info(&first.commit).unwrap();
    assert_eq!(info.parents, vec![f.head.clone()]);
    assert_eq!(info.message.lines().next(), Some("First save"));
    assert_trailers(&info.message, id.as_str());
    write(&f.repo.path, "root.txt", b"second change\n");
    let second = save(&f.repo.path, &f.target, "Second save", &[], DEFAULT_SIZE_CAP, &snapshot::SaveRule::default()).unwrap();
    assert_eq!(second.change_id, Some(id.clone()));
    let info = f.git.commit_info(&second.commit).unwrap();
    assert_eq!(info.parents, vec![first.commit]);
    assert_trailers(&info.message, id.as_str());
}

#[test]
fn save_from_snapshot_uses_captured_tree_without_resnapshotting() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"captured\n");
    let snap = snapshot_folder(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let snap_commit = snap.commit.clone();
    let snap_tree = snap.tree.clone();
    write(&f.repo.path, "later.txt", b"not captured\n");
    let saved = save_from_snapshot(&f.repo.path, &f.target, "Save captured", &f.head, snap, &snapshot::SaveRule::default()).unwrap();
    assert!(saved.outcome.written);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(saved.outcome.commit.clone()));
    let info = f.git.commit_info(&saved.outcome.commit).unwrap();
    assert_eq!(info.parents, vec![f.head.clone()]);
    assert_eq!(info.tree, snap_tree);
    assert_eq!(tree_names(&f.git, &info.tree), ["root.txt"]);
    assert_eq!(f.git.read_ref(&f.refname).unwrap(), Some(snap_commit));
    assert_eq!(run(&f.git, &["status", "--porcelain=v1", "-z"]), b"?? later.txt\0");
}

// Unix only: hook_script writes the hook with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
#[test]
fn save_from_snapshot_refusing_pre_commit_leaves_branch() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"captured\n");
    let snap = snapshot_folder(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    hook_script(&f, "pre-commit", b"exit 3\n");
    match save_from_snapshot(&f.repo.path, &f.target, "Refused captured save", &f.head, snap, &snapshot::SaveRule::default()) {
        Err(SaveError::HookRefused(r)) => assert_eq!(r.hook, "pre-commit"),
        other => panic!("expected hook refusal, got {other:?}"),
    }
    assert_eq!(f.git.read_ref("refs/heads/main").unwrap(), Some(f.head.clone()));
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
}
