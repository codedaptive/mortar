use crate::support::{blob, run, tree_names, write, Fixture};
use snapshot::{commit_paths, CommitPathsError, CommitPathsFailure, CommitPathsOutcome};
use std::fs;
use std::path::PathBuf;
// Unix only: hook_script writes the hook with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
use crate::support::hook_script;

fn commits(f: &Fixture) -> usize {
    let objects = run(&f.git, &["cat-file", "--batch-all-objects", "--batch-check=%(objecttype)"]);
    std::str::from_utf8(&objects).unwrap().lines().filter(|line| *line == "commit").count()
}

#[test]
fn commit_paths_added_and_changed_paths_set_index() {
    let f = Fixture::new(&[("changed.txt", b"old\n")]);
    write(&f.repo.path, "added.txt", b"added\n");
    write(&f.repo.path, "changed.txt", b"changed\n");
    let paths: Vec<PathBuf> = ["added.txt", "changed.txt"].into_iter().map(PathBuf::from).collect();
    let (commit, tree) = match commit_paths(&f.repo.path, &f.head, &paths, "Named paths\n").unwrap() {
        CommitPathsOutcome::Committed { commit, tree } => (commit, tree),
        CommitPathsOutcome::Same => panic!("changed paths must produce a commit"),
    };
    let info = f.git.commit_info(&commit).unwrap();
    assert_eq!(info.parents, vec![f.head.clone()]);
    assert_eq!(info.message, "Named paths\n");
    assert_eq!(info.tree, tree);
    assert_eq!(tree_names(&f.git, &tree), ["added.txt", "changed.txt", "root.txt"]);
    assert_eq!(blob(&f.git, &tree, "added.txt"), b"added\n");
    assert_eq!(blob(&f.git, &tree, "changed.txt"), b"changed\n");
    assert_eq!(run(&f.git, &["show", ":added.txt"]), b"added\n");
    assert_eq!(run(&f.git, &["show", ":changed.txt"]), b"changed\n");
}

// Unix only: hook_script writes the hook with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
#[test]
fn commit_paths_uses_commit_msg_rewrite() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"changed\n");
    hook_script(&f, "commit-msg", b"printf 'hooked message\\n' > \"$1\"\n");
    let commit = match commit_paths(&f.repo.path, &f.head, &["root.txt".into()], "Original\n").unwrap() {
        CommitPathsOutcome::Committed { commit, .. } => commit,
        CommitPathsOutcome::Same => panic!("changed path must produce a commit"),
    };
    assert_eq!(f.git.commit_info(&commit).unwrap().message, "hooked message\n");
}

// Unix only: hook_script writes the hook with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
macro_rules! refusing_paths_case {
    ($name:ident, $script:expr, $code:expr, $output:expr) => {
        #[test]
        fn $name() {
            let f = Fixture::new(&[]);
            write(&f.repo.path, "root.txt", b"refused\n");
            hook_script(&f, "pre-commit", $script);
            let index = fs::read(f.common.join("index")).unwrap();
            let before_commits = commits(&f);
            let refs = run(&f.git, &["for-each-ref"]);
            match commit_paths(&f.repo.path, &f.head, &["root.txt".into()], "Refused\n") {
                Err(CommitPathsFailure::HookRefused(r)) => {
                    assert_eq!((r.hook, r.code), ("pre-commit", $code));
                    // None: git adds its own line for a killed hook, in git's words, which the test does not pin.
                    if let Some(output) = $output {
                        assert_eq!(r.output, output);
                    }
                }
                other => panic!("expected hook refusal, got {other:?}"),
            }
            assert_eq!(fs::read(f.common.join("index")).unwrap(), index);
            assert_eq!(commits(&f), before_commits);
            assert_eq!(run(&f.git, &["for-each-ref"]), refs);
        }
    };
}
// Unix only: hook_script writes the hook with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
refusing_paths_case!(commit_paths_refusing_pre_commit, b"printf 'out-text\\n'\nprintf 'err-text\\n' >&2\nexit 3\n", 3, Some("out-text\nerr-text\n"));
// Unix only: hook_script writes the hook with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
refusing_paths_case!(commit_paths_pre_commit_killed_by_signal, b"kill -9 $$\n", 137, None::<&str>);

// Unix only: hook_script writes the hook with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit).
#[cfg(unix)]
#[test]
fn commit_paths_same_runs_no_hook() {
    let f = Fixture::new(&[]);
    hook_script(&f, "pre-commit", b"exit 3\n");
    assert!(matches!(commit_paths(&f.repo.path, &f.head, &["root.txt".into()], "Unchanged\n"), Ok(CommitPathsOutcome::Same)));
}

/// A name `to_str` cannot convert: a lone 0xFF byte on Unix, a lone surrogate on Windows.
// Unix: a path is bytes, so one byte that is not UTF-8 makes it not Unicode.
#[cfg(unix)]
fn not_unicode_name() -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(b"bad\xff.txt"))
}

// Windows: a path is UTF-16 units, so a lone surrogate makes it not Unicode.
#[cfg(windows)]
fn not_unicode_name() -> PathBuf {
    use std::os::windows::ffi::OsStringExt;
    PathBuf::from(std::ffi::OsString::from_wide(&[0x62, 0x61, 0x64, 0xD800, 0x2E, 0x74, 0x78, 0x74]))
}

#[test]
fn commit_paths_refuses_non_utf8_path_as_git() {
    let f = Fixture::new(&[]);
    let index = fs::read(f.common.join("index")).unwrap();
    let head = run(&f.git, &["rev-parse", "HEAD"]);
    let refs = run(&f.git, &["for-each-ref"]);
    let before_commits = commits(&f);
    let result = commit_paths(&f.repo.path, &f.head, &[not_unicode_name()], "Invalid path\n");

    assert_eq!(run(&f.git, &["rev-parse", "HEAD"]), head);
    assert_eq!(run(&f.git, &["for-each-ref"]), refs);
    assert_eq!(fs::read(f.common.join("index")).unwrap(), index);
    assert_eq!(commits(&f), before_commits);
    assert!(
        matches!(&result, Err(CommitPathsFailure::Paths(CommitPathsError::Git(error)))
            if error.code.is_none() && error.stderr.starts_with("not a UTF-8 path")),
        "expected non-UTF-8 path Git refusal, got {result:?}"
    );
}
