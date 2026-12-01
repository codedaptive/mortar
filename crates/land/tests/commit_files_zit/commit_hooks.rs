use crate::fixture::{install_hook, refs, run, Fixture, ACTOR, RECEIPT};
use land::{commit_files_with_commit_hooks, CommitFilesAnswer, CommitFilesError, HookedCommitFilesCommitError};
use std::path::PathBuf;

/// Stages an edit, installs `hook` as `script`, and checks the commit is refused with `code` and an output
/// `output_ok` accepts, leaving landing state, oplog, integration, index and staged paths unchanged.
fn assert_hook_refuses(hook: &str, script: &str, code: i32, output_ok: fn(&str) -> bool) {
    let (fx, squash, git) = Fixture::landed();
    fx.receipt();
    std::fs::write(fx.folder.join("a.txt"), "staged edit\n").unwrap();
    run(&git, &["add", "a.txt"]);
    install_hook(&fx, hook, script);
    let state = fx.state();
    let log = fx.log();
    let index = run(&git, &["ls-files", "--stage"]);
    let staged = run(&git, &["diff", "--cached", "--name-only"]);

    let answer = commit_files_with_commit_hooks(&git, &refs(), &[PathBuf::from(RECEIPT)], "receipt\n", ACTOR);
    let Err(HookedCommitFilesCommitError::Refused(refusal)) = answer else {
        panic!("{hook} must refuse: {answer:?}");
    };
    assert_eq!(refusal.hook, hook);
    assert_eq!(refusal.code, code, "{hook}");
    assert!(output_ok(&refusal.output), "{hook}: {:?}", refusal.output);
    assert_eq!(fx.state(), state, "{hook}");
    assert_eq!(fx.log(), log, "{hook}");
    assert_eq!(fx.branch("integration"), squash.commit, "{hook}");
    assert_eq!(run(&git, &["ls-files", "--stage"]), index, "{hook}");
    assert_eq!(run(&git, &["diff", "--cached", "--name-only"]), staged, "{hook}");
}

#[test]
fn refusing_hooks_leave_landing_and_index_unchanged() {
    let refused: fn(&str) -> bool = |output| output == "hook output\nhook error\n";
    for (hook, script, code) in [
        ("pre-commit", "#!/bin/sh\nprintf 'hook output\n'\nprintf 'hook error\n' >&2\nexit 3\n", 3),
        ("commit-msg", "#!/bin/sh\nprintf 'hook output\n'\nprintf 'hook error\n' >&2\nexit 3\n", 3),
    ] {
        assert_hook_refuses(hook, script, code, refused);
    }
}

// Windows lacks a signal.
#[cfg(unix)]
#[test]
fn a_killed_pre_commit_refuses_like_any_other() {
    // git's run-command reports the kill on stderr, naming the hook by its path inside the per-run temp repo.
    let killed: fn(&str) -> bool = |output| output.starts_with("error: ") && output.ends_with("/.git/hooks/pre-commit died of signal 9\n");
    assert_hook_refuses("pre-commit", "#!/bin/sh\nkill -9 $$\n", 137, killed);
}

#[test]
fn commit_msg_rewrite_becomes_the_committed_message() {
    let (fx, squash, git) = Fixture::landed();
    fx.receipt();
    install_hook(&fx, "commit-msg", "#!/bin/sh\nprintf 'rewritten by hook\n' > \"$1\"\n");

    let answer = commit_files_with_commit_hooks(&git, &refs(), &[PathBuf::from(RECEIPT)], "receipt\n", ACTOR).unwrap();
    let CommitFilesAnswer::Committed { commit } = answer else { panic!("changed path must be committed") };
    assert_eq!(fx.branch("integration"), commit);
    assert_eq!(fx.state(), Some(fx.state_text(&squash.commit, &commit, None)));
    assert_eq!(git.commit_info(&commit).unwrap().message, "rewritten by hook\n");
}

#[test]
fn same_content_skips_refusing_pre_commit() {
    let (fx, squash, git) = Fixture::landed();
    install_hook(&fx, "pre-commit", "#!/bin/sh\nexit 3\n");
    let state = fx.state();
    let log = fx.log();

    assert_eq!(commit_files_with_commit_hooks(&git, &refs(), &[PathBuf::from("a.txt")], "same\n", ACTOR).unwrap(), CommitFilesAnswer::Same);
    assert_eq!(fx.state(), state);
    assert_eq!(fx.log(), log);
    assert_eq!(fx.branch("integration"), squash.commit);
}

#[test]
fn absolute_path_is_refused_without_writes() {
    let (fx, squash, git) = Fixture::landed();
    let log = fx.log();
    let state = fx.state();
    let index = run(&git, &["ls-files", "--stage"]);
    let staged = run(&git, &["diff", "--cached", "--name-only"]);

    let answer = commit_files_with_commit_hooks(&git, &refs(), &[PathBuf::from("/outside")], "receipt\n", ACTOR);
    assert!(matches!(answer,
        Err(HookedCommitFilesCommitError::CommitFiles(CommitFilesError::Paths(snapshot::CommitPathsError::Absolute { path })))
            if path == std::path::Path::new("/outside")));
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.log(), log);
    assert_eq!(fx.state(), state);
    assert_eq!(run(&git, &["ls-files", "--stage"]), index);
    assert_eq!(run(&git, &["diff", "--cached", "--name-only"]), staged);
}
