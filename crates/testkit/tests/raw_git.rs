//! Real git integration for the testkit raw command helpers.

use std::fs;
use std::panic::catch_unwind;
use testkit::{raw_git, raw_git_output, RawGitOpts, TestRepo};

/// One row: its name, git's arguments, the options, and the stdout expected (None: the call must panic).
type Case<'a> = (&'a str, &'a [&'a str], RawGitOpts, Option<&'a [u8]>);

#[test]
fn raw_git_cases() {
    let repo = TestRepo::new().unwrap();
    let sub = repo.path.join("sub");
    fs::create_dir(&sub).unwrap();
    let cases: &[Case] = &[
        (
            "stdin",
            &["hash-object", "-w", "--stdin"],
            RawGitOpts { stdin: Some(b"hello\n".to_vec()), ..Default::default() },
            Some(b"ce013625030ba8dba906f756967f9e9ca394464a\n"),
        ),
        (
            "env",
            &["config", "--get", "fixture.key"],
            RawGitOpts { env: vec![
                ("GIT_CONFIG_COUNT".into(), "1".into()),
                ("GIT_CONFIG_KEY_0".into(), "fixture.key".into()),
                ("GIT_CONFIG_VALUE_0".into(), "seen".into()),
            ], ..Default::default() },
            Some(b"seen\n"),
        ),
        (
            "cwd",
            &["rev-parse", "--show-prefix"],
            RawGitOpts { cwd: Some(sub), ..Default::default() },
            Some(b"sub/\n"),
        ),
        (
            "failure",
            &["rev-parse", "--verify", "refs/heads/nope"],
            RawGitOpts::default(),
            None,
        ),
    ];
    for (name, args, opts, expected) in cases {
        let result = catch_unwind(|| raw_git(&repo.path, args, opts));
        match expected {
            Some(stdout) => {
                let output = result.unwrap();
                assert!(output.status.success(), "{name}");
                assert_eq!(output.stdout, *stdout, "{name}");
            }
            None => {
                let panic = result.expect_err("failure must panic");
                let message = panic.downcast_ref::<String>().map(String::as_str)
                    .or_else(|| panic.downcast_ref::<&str>().copied()).unwrap();
                assert!(message.contains("rev-parse"), "{name}: {message}");
                assert!(message.contains("128"), "{name}: {message}");
                assert!(message.contains("fatal:"), "{name}: {message}");
            }
        }
    }
}

#[test]
fn raw_git_output_cases() {
    let repo = TestRepo::new().unwrap();
    // A missing ref under --quiet exits 1 writing nothing: returned, not a panic.
    let output = raw_git_output(&repo.path, &["rev-parse", "--verify", "--quiet", "refs/heads/nope"], &RawGitOpts::default());
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
    assert_eq!(output.stderr, b"");
}
