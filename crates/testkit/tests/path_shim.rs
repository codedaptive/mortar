use std::process::Command;
use testkit::real_git;
#[cfg(unix)]
use testkit::{path_with_first, write_git_path_shim};

// Unix only: the PATH shim is a #!/bin/sh script run as `git`; Windows runs only git.exe.
#[cfg(unix)]
#[test]
fn path_shim_intercepts_and_delegates() {
    let dir = tempfile::tempdir().unwrap();
    let shim = write_git_path_shim(
        dir.path(),
        b"if has_arg rev-parse \"$@\"; then printf 'shimmed\n'; exit 0; fi\nexec \"$real_git\" \"$@\"\n",
    ).unwrap();
    assert_eq!(shim, dir.path().join("git"));

    let original = std::env::var_os("PATH").unwrap();
    let child_path = path_with_first(dir.path());
    let entries: Vec<_> = std::env::split_paths(&child_path).collect();
    let original_entries: Vec<_> = std::env::split_paths(&original).collect();
    assert_eq!(entries.first().unwrap(), dir.path());
    assert_eq!(&entries[1..], original_entries);
    assert_eq!(std::env::var_os("PATH").unwrap(), original);

    for (args, expected, exact) in [
        (&["-c", "x.y=1", "rev-parse", "HEAD"][..], &b"shimmed\n"[..], true),
        (&["--version"][..], &b"git version "[..], false),
    ] {
        let output = Command::new("git")
            .args(args)
            .current_dir(dir.path())
            .env("PATH", &child_path)
            .output().unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        if exact {
            assert_eq!(output.stdout, expected, "{args:?}");
        } else {
            assert!(output.stdout.starts_with(expected), "{args:?}: {output:?}");
        }
    }
}

#[test]
fn path_shim_real_git_is_an_absolute_git_file() {
    let git = real_git();
    assert!(git.is_absolute(), "{git:?}");
    assert!(git.is_file(), "{git:?}");
    let output = Command::new(git).arg("--version").output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.starts_with(b"git version "), "{output:?}");
}
