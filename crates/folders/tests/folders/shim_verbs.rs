//! GIT_WORDS, the shell shim_child puts before each git shim body, run under /bin/sh on gitio and ccvcslib argv shapes.

use std::process::Command;

use crate::support::GIT_WORDS;

#[test]
fn git_word_finds_verb_and_sub_verb_after_options_in_both_gitio_and_ccvcslib_argv() {
    let cases: &[(&[&str], &str)] = &[
        (&["-C", "/d", "sparse-checkout", "add", "--", "needed"], "sparse-checkout|add\n"),
        (&["-c", "core.sparseCheckoutCone=true", "sparse-checkout", "set", "--cone", "--", "kit/zone"], "sparse-checkout|set\n"),
        (&["-c", "x=y", "worktree", "remove", "--force", "--", "/tmp/copy"], "worktree|remove\n"),
        (&["--git-dir", "/g", "--work-tree", "/w", "read-tree", "--no-sparse-checkout", "-n", "-m", "-u", "abc"], "read-tree|abc\n"),
        (&["-c", "x=y", "update-ref", "--stdin", "-z"], "update-ref|\n"),
        (&["-c", "x=y", "maintenance", "run", "--task=gc"], "maintenance|run\n"),
        (&["-c", "core.name=maintenance", "status"], "status|\n"),
        (&["-C", "worktree", "check-ref-format", "refs/heads/rev-parse"], "check-ref-format|refs/heads/rev-parse\n"),
        (&["--version"], "|\n"),
        (&["-C"], "|\n"),
        (&["-C", "/d", "-c", "a=b", "rev-parse", "--git-common-dir"], "rev-parse|\n"),
    ];
    let script = format!(
        "set -eu\n{}\nprintf '%s|%s\\n' \"$(git_word 1 \"$@\")\" \"$(git_word 2 \"$@\")\"\n",
        std::str::from_utf8(GIT_WORDS).unwrap()
    );
    let mut failures = Vec::new();
    for (args, expected) in cases {
        let output = Command::new("/bin/sh")
            .arg("-c")
            .arg(&script)
            .arg("sh")
            .args(*args)
            .output()
            .unwrap();
        if !output.status.success() || output.stdout != expected.as_bytes() {
            failures.push(format!(
                "argv {args:?}: expected {expected:?}, got status {}, stdout {:?}, stderr {:?}",
                output.status,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
