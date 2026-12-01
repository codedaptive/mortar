use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use gitio::HookedCommitOutcome;
use std::{fs, panic::catch_unwind};
// Unix only: an exec bit; git for Windows runs a #!/bin/sh hook with its own sh without one.
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use testkit::raw_git;

#[test]
fn commit_with_hooks_refusal() {
    let cases = [
        ("pre-commit", "#!/bin/sh\nprintf 'pre out\n'\nprintf 'pre err\n' >&2\nexit 3\n", 3, "pre out\npre err\n"),
        ("commit-msg", "#!/bin/sh\nprintf 'msg out\n'\nprintf 'msg err\n' >&2\nexit 5\n", 5, "msg out\nmsg err\n"),
    ];
    let mut failed = Vec::new();
    for (name, script, code, output) in cases {
        let result = catch_unwind(|| {
            let r = repo();
            let contents = tree(&r.git, &[("file", b"contents\n")]);
            let parent = commit(&r.git, &contents, &[], "parent\n");
            set_ref(&r.git, "refs/heads/main", &parent);
            raw_git(&r.git.repo, &["symbolic-ref", "HEAD", "refs/heads/main"], &raw_opts());

            let hooks = r.path.join(".git/hooks");
            fs::create_dir_all(&hooks).unwrap();
            let hook = hooks.join(name);
            fs::write(&hook, script).unwrap();
            // Unix only: an exec bit; git for Windows runs a #!/bin/sh hook with its own sh without one.
            #[cfg(unix)]
            fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
            if name == "pre-commit" {
                let hook = hooks.join("commit-msg");
                fs::write(&hook, "#!/bin/sh\ntouch .git/commit-msg-ran\n").unwrap();
                // Unix only: an exec bit; git for Windows runs a #!/bin/sh hook with its own sh without one.
                #[cfg(unix)]
                fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
            }

            let head = raw_git(&r.git.repo, &["rev-parse", "HEAD"], &raw_opts()).stdout;
            let refs = raw_git(&r.git.repo, &["for-each-ref"], &raw_opts()).stdout;
            let answer = r.git.commit_with_hooks(&contents, std::slice::from_ref(&parent), "hooked\n", None, None);
            assert_eq!(raw_git(&r.git.repo, &["rev-parse", "HEAD"], &raw_opts()).stdout, head, "{name}");
            assert_eq!(raw_git(&r.git.repo, &["for-each-ref"], &raw_opts()).stdout, refs, "{name}");
            if name == "pre-commit" {
                assert!(!r.path.join(".git/commit-msg-ran").exists(), "commit-msg ran after pre-commit refused");
            }
            let refusal = match answer {
                Ok(HookedCommitOutcome::Refused(refusal)) => refusal,
                other => panic!("{name}: expected refusal, got {other:?}"),
            };
            assert_eq!(refusal.hook, name, "{name}");
            assert_eq!(refusal.output, output, "{name}");
            assert_eq!(refusal.code, code, "{name}");
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
